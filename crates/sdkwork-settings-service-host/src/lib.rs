//! SDKWork Settings 进程内服务容器。
//!
//! 持有数据库连接池,编排用户偏好、租户配置与系统配置的领域服务,
//! 负责输入校验、雪花 ID 生成、审计日志与事务执行。
//!
//! 校验与字符串工具复用 [`sdkwork_utils_rust`] 与 [`sdkwork_settings_contract`],
//! ID 生成复用 [`sdkwork_platform_id_service`] 的雪花算法。

mod error;

mod cors_policy;

pub use error::ServiceError;

pub use cors_policy::{
    CORS_POLICY_CHANGE_CHANNEL, CORS_POLICY_TENANT_SCOPE_ENV, CorsPolicy, DEFAULT_CORS_ENVIRONMENT,
    MAX_CORS_ALLOWED_ORIGINS, MAX_CORS_ORIGIN_LENGTH, UpdateCorsPolicyRequest,
    canonical_lifecycle_environment, cors_environment_is_production_like, cors_policy_tenant_scope,
    normalize_environment, normalize_update as normalize_cors_update,
};

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use sdkwork_database_sqlx::DatabasePool;
use sdkwork_platform_id_service::SnowflakeIdGenerator;
use sdkwork_settings_contract::{
    BulkUpdateUserPreferenceItem, EnterpriseAdminPreferences, SystemSetting, TenantConfig,
    UpdateEnterpriseAdminPreferencesRequest, UserPreference,
    default_enterprise_admin_preference_values, enterprise_admin_proxy_credential_configured,
    merge_enterprise_admin_preferences, validate_config_key,
    validate_enterprise_admin_preference_values, validate_namespace, validate_preference_value,
    validate_value_size,
};
use serde_json::Value;
use sqlx::FromRow;

/// 雪花 ID 节点号环境变量。
const SETTINGS_ID_NODE_ID_ENV: &str = "SDKWORK_SETTINGS_ID_NODE_ID";

/// Atomic optimistic-concurrency write. The insert branch only accepts version 1.
pub const ENTERPRISE_ADMIN_PREFERENCE_UPSERT_SQL: &str = r#"
INSERT INTO stg_enterprise_admin_preference
    (id, tenant_id, organization_id, preference_values, version, created_at, updated_at, created_by, updated_by)
SELECT $1, $2, $3, $4, $5, $6, $6, $7, $7
WHERE $8 = 1
ON CONFLICT (tenant_id, organization_id) DO UPDATE SET
    preference_values = EXCLUDED.preference_values,
    version = stg_enterprise_admin_preference.version + 1,
    updated_at = EXCLUDED.updated_at,
    updated_by = EXCLUDED.updated_by
WHERE stg_enterprise_admin_preference.version = $8
RETURNING preference_values, version, updated_at
"#;

/// Settings 服务容器。
pub struct SettingsServiceHost {
    pool: DatabasePool,
    id_generator: SnowflakeIdGenerator,
}

impl SettingsServiceHost {
    /// 基于已有连接池构造服务容器。
    ///
    /// 雪花节点号优先取自 `SDKWORK_SETTINGS_ID_NODE_ID`,缺省回退到 0
    /// (适合开发/测试;生产应使用数据库分配的稳定节点号)。
    pub fn new(pool: DatabasePool) -> Self {
        let node_id = std::env::var(SETTINGS_ID_NODE_ID_ENV)
            .ok()
            .and_then(|value| value.trim().parse::<u16>().ok())
            .unwrap_or(0);
        let id_generator = match SnowflakeIdGenerator::new(node_id) {
            Ok(generator) => generator,
            Err(error) => {
                tracing::warn!(?error, "snowflake init failed; falling back to node 0");
                SnowflakeIdGenerator::new(0).expect("snowflake node 0 must initialize")
            }
        };
        Self { pool, id_generator }
    }

    pub fn pool(&self) -> &DatabasePool {
        &self.pool
    }

    /// 生成下一个雪花 ID。
    fn next_id(&self) -> Result<i64, ServiceError> {
        self.id_generator
            .generate()
            .map_err(|error| ServiceError::Internal(format!("雪花 ID 生成失败: {error:?}")))
    }

    // -----------------------------------------------------------------
    // 用户偏好 (user preference)
    // -----------------------------------------------------------------

    /// 获取单个用户偏好。
    pub async fn get_user_preference(
        &self,
        tenant_id: &str,
        user_id: &str,
        namespace: &str,
        key: &str,
    ) -> Result<Option<UserPreference>, ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        tracing::debug!(tenant_id, user_id, namespace, key, "查询用户偏好");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, UserPreferenceRow>(
                    "SELECT id, tenant_id, user_id, namespace, preference_key, preference_value, value_type, created_at, updated_at, created_by, updated_by FROM stg_user_preference \
                     WHERE tenant_id = $1 AND user_id = $2 AND namespace = $3 AND preference_key = $4",
                )
                .bind(tenant_id)
                .bind(user_id)
                .bind(namespace)
                .bind(key)
                .fetch_optional(pool)
                .await?;
                Ok(row.map(UserPreference::from))
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 列出某用户在指定 namespace 下的全部偏好。
    pub async fn list_user_preferences(
        &self,
        tenant_id: &str,
        user_id: &str,
        namespace: &str,
    ) -> Result<Vec<UserPreference>, ServiceError> {
        validate_namespace(namespace)?;
        tracing::debug!(tenant_id, user_id, namespace, "列出用户偏好");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let rows = sqlx::query_as::<_, UserPreferenceRow>(
                    "SELECT id, tenant_id, user_id, namespace, preference_key, preference_value, value_type, created_at, updated_at, created_by, updated_by FROM stg_user_preference \
                     WHERE tenant_id = $1 AND user_id = $2 AND namespace = $3",
                )
                .bind(tenant_id)
                .bind(user_id)
                .bind(namespace)
                .fetch_all(pool)
                .await?;
                Ok(rows.into_iter().map(UserPreference::from).collect())
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 更新(或新建)用户偏好,返回最终生效的记录。
    #[allow(clippy::too_many_arguments)]
    pub async fn update_user_preference(
        &self,
        tenant_id: &str,
        user_id: &str,
        namespace: &str,
        key: &str,
        value: Value,
        value_type: String,
        operator_id: &str,
    ) -> Result<UserPreference, ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        validate_preference_value(&value, &value_type)?;
        let id = self.next_id()?;
        let now = Utc::now();
        tracing::info!(
            tenant_id,
            user_id,
            namespace,
            key,
            operator_id,
            "更新用户偏好"
        );
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, UserPreferenceRow>(
                    "INSERT INTO stg_user_preference \
                     (id, tenant_id, user_id, namespace, preference_key, preference_value, value_type, created_at, updated_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8) \
                     ON CONFLICT (tenant_id, user_id, namespace, preference_key) DO UPDATE SET \
                     preference_value = EXCLUDED.preference_value, \
                     value_type = EXCLUDED.value_type, \
                     updated_at = EXCLUDED.updated_at \
                     RETURNING id, tenant_id, user_id, namespace, preference_key, preference_value, value_type, created_at, updated_at, created_by, updated_by",
                )
                .bind(id)
                .bind(tenant_id)
                .bind(user_id)
                .bind(namespace)
                .bind(key)
                .bind(value)
                .bind(&value_type)
                .bind(now)
                .fetch_one(pool)
                .await?;
                Ok(row.into())
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 在单个数据库事务中批量更新用户偏好。
    pub async fn bulk_update_user_preferences(
        &self,
        tenant_id: &str,
        user_id: &str,
        items: Vec<BulkUpdateUserPreferenceItem>,
        operator_id: &str,
    ) -> Result<Vec<UserPreference>, ServiceError> {
        validate_bulk_preference_updates(&items)?;
        let now = Utc::now();
        tracing::info!(
            tenant_id,
            user_id,
            operator_id,
            count = items.len(),
            "批量更新用户偏好"
        );
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let mut transaction = pool.begin().await?;
                let mut results = Vec::with_capacity(items.len());
                for item in items {
                    let id = self.next_id()?;
                    let row = sqlx::query_as::<_, UserPreferenceRow>(
                        "INSERT INTO stg_user_preference \
                         (id, tenant_id, user_id, namespace, preference_key, preference_value, value_type, created_at, updated_at) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8) \
                         ON CONFLICT (tenant_id, user_id, namespace, preference_key) DO UPDATE SET \
                         preference_value = EXCLUDED.preference_value, \
                         value_type = EXCLUDED.value_type, \
                         updated_at = EXCLUDED.updated_at \
                         RETURNING id, tenant_id, user_id, namespace, preference_key, preference_value, value_type, created_at, updated_at, created_by, updated_by",
                    )
                    .bind(id)
                    .bind(tenant_id)
                    .bind(user_id)
                    .bind(item.namespace)
                    .bind(item.preference_key)
                    .bind(item.value)
                    .bind(item.value_type)
                    .bind(now)
                    .fetch_one(&mut *transaction)
                    .await?;
                    results.push(UserPreference::from(row));
                }
                transaction.commit().await?;
                Ok(results)
            }
            _ => Err(ServiceError::Database(format!(
                "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
            ))),
        }
    }

    /// 删除用户偏好。`operator_id` 用于审计日志。
    pub async fn delete_user_preference(
        &self,
        tenant_id: &str,
        user_id: &str,
        namespace: &str,
        key: &str,
        operator_id: &str,
    ) -> Result<(), ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        tracing::info!(
            tenant_id,
            user_id,
            namespace,
            key,
            operator_id,
            "删除用户偏好"
        );
        let affected = match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                sqlx::query(
                    "DELETE FROM stg_user_preference \
                     WHERE tenant_id = $1 AND user_id = $2 AND namespace = $3 AND preference_key = $4",
                )
                .bind(tenant_id)
                .bind(user_id)
                .bind(namespace)
                .bind(key)
                .execute(pool)
                .await?
                .rows_affected()
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        };
        if affected == 0 {
            return Err(ServiceError::NotFound);
        }
        Ok(())
    }

    // -----------------------------------------------------------------
    // 租户配置 (tenant config)
    // -----------------------------------------------------------------

    /// 获取单个租户配置。
    pub async fn get_tenant_config(
        &self,
        tenant_id: &str,
        namespace: &str,
        key: &str,
    ) -> Result<Option<TenantConfig>, ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        tracing::debug!(tenant_id, namespace, key, "查询租户配置");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, TenantConfigRow>(
                    "SELECT id, tenant_id, namespace, config_key, config_value, value_type, created_at, updated_at, created_by, updated_by FROM stg_tenant_config \
                     WHERE tenant_id = $1 AND namespace = $2 AND config_key = $3",
                )
                .bind(tenant_id)
                .bind(namespace)
                .bind(key)
                .fetch_optional(pool)
                .await?;
                Ok(row.map(TenantConfig::from))
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 列出某租户在指定 namespace 下的全部配置。
    pub async fn list_tenant_configs(
        &self,
        tenant_id: &str,
        namespace: &str,
    ) -> Result<Vec<TenantConfig>, ServiceError> {
        validate_namespace(namespace)?;
        tracing::debug!(tenant_id, namespace, "列出租户配置");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let rows = sqlx::query_as::<_, TenantConfigRow>(
                    "SELECT id, tenant_id, namespace, config_key, config_value, value_type, created_at, updated_at, created_by, updated_by FROM stg_tenant_config \
                     WHERE tenant_id = $1 AND namespace = $2",
                )
                .bind(tenant_id)
                .bind(namespace)
                .fetch_all(pool)
                .await?;
                Ok(rows.into_iter().map(TenantConfig::from).collect())
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 更新(或新建)租户配置。
    pub async fn update_tenant_config(
        &self,
        tenant_id: &str,
        namespace: &str,
        key: &str,
        value: Value,
        value_type: String,
        operator_id: &str,
    ) -> Result<TenantConfig, ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        validate_value_size(&value)?;
        let id = self.next_id()?;
        let now = Utc::now();
        tracing::info!(tenant_id, namespace, key, operator_id, "更新租户配置");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, TenantConfigRow>(
                    "INSERT INTO stg_tenant_config \
                     (id, tenant_id, namespace, config_key, config_value, value_type, created_at, updated_at, created_by, updated_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $7, $8, $8) \
                     ON CONFLICT (tenant_id, namespace, config_key) DO UPDATE SET \
                     config_value = EXCLUDED.config_value, \
                     value_type = EXCLUDED.value_type, \
                     updated_at = EXCLUDED.updated_at, \
                     updated_by = EXCLUDED.updated_by \
                     RETURNING id, tenant_id, namespace, config_key, config_value, value_type, created_at, updated_at, created_by, updated_by",
                )
                .bind(id)
                .bind(tenant_id)
                .bind(namespace)
                .bind(key)
                .bind(value)
                .bind(&value_type)
                .bind(now)
                .bind(operator_id)
                .fetch_one(pool)
                .await?;
                Ok(row.into())
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 删除租户配置。
    pub async fn delete_tenant_config(
        &self,
        tenant_id: &str,
        namespace: &str,
        key: &str,
        operator_id: &str,
    ) -> Result<(), ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        tracing::info!(tenant_id, namespace, key, operator_id, "删除租户配置");
        let affected = match &self.pool {
            DatabasePool::Postgres(pool, _) => sqlx::query(
                "DELETE FROM stg_tenant_config \
                     WHERE tenant_id = $1 AND namespace = $2 AND config_key = $3",
            )
            .bind(tenant_id)
            .bind(namespace)
            .bind(key)
            .execute(pool)
            .await?
            .rows_affected(),
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        };
        if affected == 0 {
            return Err(ServiceError::NotFound);
        }
        Ok(())
    }

    // -----------------------------------------------------------------
    // 系统配置 (system setting)
    // -----------------------------------------------------------------

    /// 获取单个系统配置。
    pub async fn get_system_setting(
        &self,
        namespace: &str,
        key: &str,
    ) -> Result<Option<SystemSetting>, ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        tracing::debug!(namespace, key, "查询系统配置");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, SystemSettingRow>(
                    "SELECT id, namespace, setting_key, setting_value, value_type, scope, scope_value, created_at, updated_at, created_by, updated_by FROM stg_system_setting \
                     WHERE namespace = $1 AND setting_key = $2",
                )
                .bind(namespace)
                .bind(key)
                .fetch_optional(pool)
                .await?;
                Ok(row.map(SystemSetting::from))
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 列出指定 namespace 下的全部系统配置。
    pub async fn list_system_settings(
        &self,
        namespace: &str,
    ) -> Result<Vec<SystemSetting>, ServiceError> {
        validate_namespace(namespace)?;
        tracing::debug!(namespace, "列出系统配置");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let rows = sqlx::query_as::<_, SystemSettingRow>(
                    "SELECT id, namespace, setting_key, setting_value, value_type, scope, scope_value, created_at, updated_at, created_by, updated_by FROM stg_system_setting WHERE namespace = $1",
                )
                .bind(namespace)
                .fetch_all(pool)
                .await?;
                Ok(rows.into_iter().map(SystemSetting::from).collect())
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 更新(或新建)系统配置。
    #[allow(clippy::too_many_arguments)]
    pub async fn update_system_setting(
        &self,
        namespace: &str,
        key: &str,
        value: Value,
        value_type: String,
        scope: String,
        scope_value: Option<String>,
        operator_id: &str,
    ) -> Result<SystemSetting, ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        validate_value_size(&value)?;
        let id = self.next_id()?;
        let now = Utc::now();
        tracing::info!(namespace, key, scope, operator_id, "更新系统配置");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, SystemSettingRow>(
                    "INSERT INTO stg_system_setting \
                     (id, namespace, setting_key, setting_value, value_type, scope, scope_value, created_at, updated_at, created_by, updated_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8, $9, $9) \
                     ON CONFLICT (namespace, setting_key) DO UPDATE SET \
                     setting_value = EXCLUDED.setting_value, \
                     value_type = EXCLUDED.value_type, \
                     scope = EXCLUDED.scope, \
                     scope_value = EXCLUDED.scope_value, \
                     updated_at = EXCLUDED.updated_at, \
                     updated_by = EXCLUDED.updated_by \
                     RETURNING id, namespace, setting_key, setting_value, value_type, scope, scope_value, created_at, updated_at, created_by, updated_by",
                )
                .bind(id)
                .bind(namespace)
                .bind(key)
                .bind(value)
                .bind(&value_type)
                .bind(&scope)
                .bind(scope_value)
                .bind(now)
                .bind(operator_id)
                .fetch_one(pool)
                .await?;
                Ok(row.into())
            }
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        }
    }

    /// 删除系统配置。
    pub async fn delete_system_setting(
        &self,
        namespace: &str,
        key: &str,
        operator_id: &str,
    ) -> Result<(), ServiceError> {
        validate_namespace(namespace)?;
        validate_config_key(key)?;
        tracing::info!(namespace, key, operator_id, "删除系统配置");
        let affected = match &self.pool {
            DatabasePool::Postgres(pool, _) => sqlx::query(
                "DELETE FROM stg_system_setting \
                     WHERE namespace = $1 AND setting_key = $2",
            )
            .bind(namespace)
            .bind(key)
            .execute(pool)
            .await?
            .rows_affected(),
            _ => {
                return Err(ServiceError::Database(format!(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                )));
            }
        };
        if affected == 0 {
            return Err(ServiceError::NotFound);
        }
        Ok(())
    }

    // -----------------------------------------------------------------
    // 企业后台组织偏好 (enterprise admin preferences)
    // -----------------------------------------------------------------

    /// 读取组织范围的企业后台偏好;无记录时返回商业默认值,不写入数据库。
    pub async fn retrieve_enterprise_admin_preferences(
        &self,
        tenant_id: &str,
        organization_id: &str,
    ) -> Result<EnterpriseAdminPreferences, ServiceError> {
        validate_organization_scope(tenant_id, organization_id)?;
        tracing::debug!(tenant_id, organization_id, "查询企业后台组织偏好");
        let proxy_credential_configured = enterprise_admin_proxy_credential_configured();
        match self
            .load_enterprise_admin_preference_row(tenant_id, organization_id)
            .await?
        {
            Some(row) => self.to_enterprise_admin_preferences(row, proxy_credential_configured),
            None => Ok(EnterpriseAdminPreferences::defaults(
                Utc::now(),
                proxy_credential_configured,
            )),
        }
    }

    /// 以乐观并发方式更新组织偏好;版本不匹配返回 [`ServiceError::Conflict`]。
    pub async fn update_enterprise_admin_preferences(
        &self,
        tenant_id: &str,
        organization_id: &str,
        operator_id: Option<i64>,
        request: UpdateEnterpriseAdminPreferencesRequest,
    ) -> Result<EnterpriseAdminPreferences, ServiceError> {
        validate_organization_scope(tenant_id, organization_id)?;
        if request.expected_version < 1 {
            return Err(ServiceError::Validation(
                "expectedVersion must be at least 1".to_owned(),
            ));
        }
        validate_enterprise_admin_preference_values(&request.values)
            .map_err(ServiceError::Validation)?;

        let current = match self
            .load_enterprise_admin_preference_row(tenant_id, organization_id)
            .await?
        {
            Some(row) => row.preference_values,
            None => Value::Object(default_enterprise_admin_preference_values()),
        };
        let current = current.as_object().ok_or_else(|| {
            ServiceError::Database(
                "enterprise admin preference values must be a JSON object".to_owned(),
            )
        })?;
        let merged = merge_enterprise_admin_preferences(current, &request.values)
            .map_err(ServiceError::Validation)?;

        // The virtual default is version 1, so the first persisted write must be version 2.
        let inserted_version = advance_preference_version(request.expected_version)?;
        let id = self.next_id()?;
        let now = Utc::now();
        tracing::info!(
            tenant_id,
            organization_id,
            expected_version = request.expected_version,
            "更新企业后台组织偏好"
        );

        let row = match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                sqlx::query_as::<_, EnterpriseAdminPreferenceMetaRow>(
                    ENTERPRISE_ADMIN_PREFERENCE_UPSERT_SQL,
                )
                .bind(id)
                .bind(tenant_id)
                .bind(organization_id)
                .bind(Value::Object(merged))
                .bind(inserted_version)
                .bind(now)
                .bind(operator_id)
                .bind(request.expected_version)
                .fetch_optional(pool)
                .await?
            }
            _ => {
                return Err(ServiceError::Database(
                    "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)".to_owned(),
                ));
            }
        };

        match row {
            Some(row) => {
                let values = row
                    .preference_values
                    .as_object()
                    .ok_or_else(|| {
                        ServiceError::Database(
                            "enterprise admin preference values must be a JSON object".to_owned(),
                        )
                    })?
                    .clone();
                Ok(EnterpriseAdminPreferences {
                    id: "current".to_owned(),
                    values,
                    version: row.version,
                    updated_at: row.updated_at,
                    proxy_credential_configured: enterprise_admin_proxy_credential_configured(),
                })
            }
            None => Err(ServiceError::Conflict),
        }
    }

    async fn load_enterprise_admin_preference_row(
        &self,
        tenant_id: &str,
        organization_id: &str,
    ) -> Result<Option<EnterpriseAdminPreferenceMetaRow>, ServiceError> {
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, EnterpriseAdminPreferenceMetaRow>(
                    "SELECT preference_values, version, updated_at \
                     FROM stg_enterprise_admin_preference \
                     WHERE tenant_id = $1 AND organization_id = $2",
                )
                .bind(tenant_id)
                .bind(organization_id)
                .fetch_optional(pool)
                .await?;
                Ok(row)
            }
            _ => Err(ServiceError::Database(
                "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)".to_owned(),
            )),
        }
    }

    fn to_enterprise_admin_preferences(
        &self,
        row: EnterpriseAdminPreferenceMetaRow,
        proxy_credential_configured: bool,
    ) -> Result<EnterpriseAdminPreferences, ServiceError> {
        let stored = row.preference_values.as_object().ok_or_else(|| {
            ServiceError::Database(
                "enterprise admin preference values must be a JSON object".to_owned(),
            )
        })?;
        let values = merge_enterprise_admin_preferences(
            &default_enterprise_admin_preference_values(),
            stored,
        )
        .map_err(ServiceError::Validation)?;
        Ok(EnterpriseAdminPreferences {
            id: "current".to_owned(),
            values,
            version: row.version,
            updated_at: row.updated_at,
            proxy_credential_configured,
        })
    }
}

fn advance_preference_version(expected_version: i64) -> Result<i64, ServiceError> {
    expected_version.checked_add(1).ok_or_else(|| {
        ServiceError::Validation("expectedVersion is too large to advance".to_owned())
    })
}

fn validate_bulk_preference_updates(
    items: &[BulkUpdateUserPreferenceItem],
) -> Result<(), ServiceError> {
    const MAX_ITEMS: usize = 100;
    if items.is_empty() {
        return Err(ServiceError::Validation(
            "items must contain at least one preference update".to_owned(),
        ));
    }
    if items.len() > MAX_ITEMS {
        return Err(ServiceError::Validation(format!(
            "items must contain at most {MAX_ITEMS} preference updates"
        )));
    }
    let mut targets = HashSet::with_capacity(items.len());
    for item in items {
        validate_namespace(&item.namespace)?;
        validate_config_key(&item.preference_key)?;
        validate_preference_value(&item.value, &item.value_type)?;
        if !targets.insert((item.namespace.as_str(), item.preference_key.as_str())) {
            return Err(ServiceError::Validation(format!(
                "duplicate preference target: {}/{}",
                item.namespace, item.preference_key
            )));
        }
    }
    Ok(())
}

fn validate_organization_scope(tenant_id: &str, organization_id: &str) -> Result<(), ServiceError> {
    if tenant_id.trim().is_empty() {
        return Err(ServiceError::Validation(
            "tenant_id must not be empty".to_owned(),
        ));
    }
    let organization_id = organization_id.trim();
    if organization_id.is_empty() || organization_id == "0" {
        return Err(ServiceError::Validation(
            "an active organization is required".to_owned(),
        ));
    }
    Ok(())
}

// -----------------------------------------------------------------
// 内部行映射结构
// -----------------------------------------------------------------

#[derive(Debug, FromRow)]
struct EnterpriseAdminPreferenceMetaRow {
    preference_values: Value,
    version: i64,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct UserPreferenceRow {
    id: i64,
    tenant_id: String,
    user_id: String,
    namespace: String,
    preference_key: String,
    preference_value: Value,
    value_type: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    created_by: Option<String>,
    updated_by: Option<String>,
}

impl From<UserPreferenceRow> for UserPreference {
    fn from(row: UserPreferenceRow) -> Self {
        UserPreference {
            id: row.id,
            tenant_id: row.tenant_id,
            user_id: row.user_id,
            namespace: row.namespace,
            preference_key: row.preference_key,
            preference_value: row.preference_value,
            value_type: row.value_type,
            created_at: row.created_at,
            updated_at: row.updated_at,
            created_by: row.created_by,
            updated_by: row.updated_by,
        }
    }
}

#[derive(Debug, FromRow)]
struct TenantConfigRow {
    id: i64,
    tenant_id: String,
    namespace: String,
    config_key: String,
    config_value: Value,
    value_type: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    created_by: String,
    updated_by: String,
}

impl From<TenantConfigRow> for TenantConfig {
    fn from(row: TenantConfigRow) -> Self {
        TenantConfig {
            id: row.id,
            tenant_id: row.tenant_id,
            namespace: row.namespace,
            config_key: row.config_key,
            config_value: row.config_value,
            value_type: row.value_type,
            created_at: row.created_at,
            updated_at: row.updated_at,
            created_by: row.created_by,
            updated_by: row.updated_by,
        }
    }
}

#[derive(Debug, FromRow)]
struct SystemSettingRow {
    id: i64,
    namespace: String,
    setting_key: String,
    setting_value: Value,
    value_type: String,
    scope: String,
    scope_value: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    created_by: String,
    updated_by: String,
}

impl From<SystemSettingRow> for SystemSetting {
    fn from(row: SystemSettingRow) -> Self {
        SystemSetting {
            id: row.id,
            namespace: row.namespace,
            setting_key: row.setting_key,
            setting_value: row.setting_value,
            value_type: row.value_type,
            scope: row.scope,
            scope_value: row.scope_value,
            created_at: row.created_at,
            updated_at: row.updated_at,
            created_by: row.created_by,
            updated_by: row.updated_by,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_queries_use_materialized_schema_tables() {
        let baseline =
            include_str!("../../../database/ddl/baseline/postgres/0001_settings_baseline.sql");
        for table in [
            "stg_user_preference",
            "stg_tenant_config",
            "stg_system_setting",
        ] {
            assert!(baseline.contains(&format!("CREATE TABLE IF NOT EXISTS {table} (")));
            assert!(!include_str!("lib.rs").contains(&format!(
                "FROM settings_{}",
                table.trim_start_matches("stg_")
            )));
        }
    }

    #[test]
    fn bulk_preference_updates_validate_limits_targets_and_values() {
        let item = |namespace: &str, key: &str| BulkUpdateUserPreferenceItem {
            namespace: namespace.to_owned(),
            preference_key: key.to_owned(),
            value: Value::Object(serde_json::Map::new()),
            value_type: "object".to_owned(),
        };
        assert!(validate_bulk_preference_updates(&[]).is_err());
        assert!(validate_bulk_preference_updates(&vec![item("ui", "theme"); 101]).is_err());
        assert!(
            validate_bulk_preference_updates(&[item("ui", "theme"), item("ui", "theme"),]).is_err()
        );
        assert!(validate_bulk_preference_updates(&[item("UI", "theme")]).is_err());
        assert!(validate_bulk_preference_updates(&[item("ui", "theme")]).is_ok());
        let invalid_type = BulkUpdateUserPreferenceItem {
            value_type: "unknown".to_owned(),
            ..item("ui", "theme")
        };
        assert!(validate_bulk_preference_updates(&[invalid_type]).is_err());
        let invalid_value = BulkUpdateUserPreferenceItem {
            value: Value::Array(Vec::new()),
            ..item("ui", "theme")
        };
        assert!(validate_bulk_preference_updates(&[invalid_value]).is_err());
    }

    #[test]
    fn bulk_preference_updates_share_one_transaction() {
        let source = include_str!("lib.rs");
        let method = source
            .split("pub async fn bulk_update_user_preferences")
            .nth(1)
            .expect("bulk update method")
            .split("pub async fn delete_user_preference")
            .next()
            .expect("single update boundary");
        assert!(method.contains("pool.begin().await?"));
        assert!(method.contains(".fetch_one(&mut *transaction)"));
        assert!(method.contains("transaction.commit().await?"));
    }

    #[test]
    fn organization_scope_requires_active_organization() {
        assert!(validate_organization_scope("tenant-1", "org-1").is_ok());
        assert!(validate_organization_scope("", "org-1").is_err());
        assert!(validate_organization_scope("tenant-1", "").is_err());
        assert!(validate_organization_scope("tenant-1", "0").is_err());
        assert!(validate_organization_scope("tenant-1", "   ").is_err());
    }

    #[test]
    fn first_write_advances_virtual_default_and_rejects_version_overflow() {
        assert_eq!(advance_preference_version(1).unwrap(), 2);
        assert!(advance_preference_version(i64::MAX).is_err());
    }

    #[test]
    fn upsert_is_atomic_and_version_guarded() {
        let normalized = ENTERPRISE_ADMIN_PREFERENCE_UPSERT_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(normalized.contains("ON CONFLICT (tenant_id, organization_id) DO UPDATE"));
        assert!(normalized.contains("version = stg_enterprise_admin_preference.version + 1"));
        assert!(normalized.contains("WHERE stg_enterprise_admin_preference.version = $8"));
        assert!(normalized.contains("WHERE $8 = 1"));
        assert!(normalized.contains("RETURNING preference_values, version, updated_at"));
    }

    /// Production incident: `stg_enterprise_admin_preference` was folded into
    /// the consolidated baseline (152d49e) with no incremental migration, so
    /// databases initialized from an earlier baseline never created the table
    /// and every `preferences.retrieve` failed with
    /// `relation "stg_enterprise_admin_preference" does not exist`.
    /// 0004 must ship the same table the baseline defines; a future baseline
    /// edit that drops or renames a column/constraint without amending 0004
    /// (or a new migration) breaks this pin instead of production.
    #[test]
    fn enterprise_admin_preference_migration_ships_the_baseline_table() {
        let baseline =
            include_str!("../../../database/ddl/baseline/postgres/0001_settings_baseline.sql");
        let migration = include_str!(
            "../../../database/migrations/postgres/0004_enterprise_admin_preference.up.sql"
        );
        for source in [baseline, migration] {
            assert!(
                source.contains("CREATE TABLE IF NOT EXISTS stg_enterprise_admin_preference (")
            );
            for fragment in [
                "id BIGINT NOT NULL",
                "tenant_id TEXT NOT NULL",
                "organization_id TEXT NOT NULL DEFAULT '0'",
                "preference_values JSONB NOT NULL",
                "version BIGINT NOT NULL DEFAULT 1",
                "CONSTRAINT pk_stg_enterprise_admin_preference PRIMARY KEY (id)",
                "CONSTRAINT uk_stg_enterprise_admin_preference_tenant_org UNIQUE (tenant_id, organization_id)",
                "CONSTRAINT ck_stg_enterprise_admin_preference_version CHECK (version >= 1)",
            ] {
                assert!(
                    source.contains(fragment),
                    "enterprise admin preference DDL is missing `{fragment}`"
                );
            }
        }
    }

    /// Live proof of the repair path: start from the production shape (schema
    /// at the earlier baseline, no enterprise admin table), apply 0004, then
    /// the exact service calls behind `preferences.retrieve`/`update` must
    /// succeed — before 0004 they failed with `relation ... does not exist`.
    ///
    /// ```text
    /// SDKWORK_ENTERPRISE_ADMIN_MIGRATION_DATABASE_URL=postgres://user:pass@127.0.0.1:5432/db \
    ///   cargo test -p sdkwork-settings-service-host --lib \
    ///   enterprise_admin_preferences_recover_after_migration_0004 -- --ignored
    /// ```
    #[tokio::test]
    #[ignore = "requires SDKWORK_ENTERPRISE_ADMIN_MIGRATION_DATABASE_URL"]
    async fn enterprise_admin_preferences_recover_after_migration_0004() {
        use sdkwork_database_config::DatabaseConfig;
        use sdkwork_database_sqlx::{DatabasePool, PoolContext};
        use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

        let url = std::env::var("SDKWORK_ENTERPRISE_ADMIN_MIGRATION_DATABASE_URL").expect(
            "SDKWORK_ENTERPRISE_ADMIN_MIGRATION_DATABASE_URL must point at a PostgreSQL database",
        );
        let options: PgConnectOptions = url.parse().expect("valid PostgreSQL URL");
        let options = options.options([("search_path", "enterprise_admin_migration_test")]);
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .expect("connect");
        sqlx::query("CREATE SCHEMA IF NOT EXISTS enterprise_admin_migration_test")
            .execute(&pool)
            .await
            .expect("create schema");
        sqlx::query(
            "DROP TABLE IF EXISTS enterprise_admin_migration_test.stg_enterprise_admin_preference",
        )
        .execute(&pool)
        .await
        .expect("drop table to reproduce the repair state");

        sqlx::raw_sql(include_str!(
            "../../../database/migrations/postgres/0004_enterprise_admin_preference.up.sql"
        ))
        .execute(&pool)
        .await
        .expect("apply migration 0004");

        let host = SettingsServiceHost::new(DatabasePool::Postgres(
            pool.clone(),
            PoolContext {
                config: DatabaseConfig::default(),
            },
        ));
        let before = host
            .retrieve_enterprise_admin_preferences("tenant-1", "org-1")
            .await
            .expect("retrieve after migration returns the virtual defaults");
        assert_eq!(1, before.version);

        let mut values = serde_json::Map::new();
        values.insert(
            "companyName".to_owned(),
            Value::String("Migration Test".to_owned()),
        );
        let saved = host
            .update_enterprise_admin_preferences(
                "tenant-1",
                "org-1",
                Some(7),
                UpdateEnterpriseAdminPreferencesRequest {
                    values,
                    expected_version: 1,
                },
            )
            .await
            .expect("first update after migration");
        assert_eq!(2, saved.version);

        let after = host
            .retrieve_enterprise_admin_preferences("tenant-1", "org-1")
            .await
            .expect("retrieve persisted row");
        assert_eq!(2, after.version);
        assert_eq!(
            Value::String("Migration Test".to_owned()),
            after.values["companyName"]
        );
    }
}
