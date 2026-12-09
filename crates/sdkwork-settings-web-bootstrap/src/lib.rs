//! SDKWork Settings HTTP 服务引导模块。
//!
//! 本 crate 负责 Settings 服务的 Web 框架引导与路由装配,接入 `sdkwork-web-framework`。
//! 通过 [`service_router`] 挂载 `/healthz`、`/readyz`、`/livez`、`/metrics` 等基础设施探测,
//! 通过 [`create_settings_router`] 装配 app-api 与 backend-api 路由。
//!
//! 上游服务进程(如 `sdkwork-api-settings-standalone-gateway`)
//! 通过本 crate 完成引导,而非自行构造拦截链。

use std::sync::Arc;

use axum::Router;
use sdkwork_iam_web_adapter::iam_web_request_context_resolver_from_env;
use sdkwork_routes_settings_app_api::routes as app_api_routes;
use sdkwork_routes_settings_backend_api::{
    PlatformCorsAuthorizer, routes as backend_api_routes, routes_with_platform_cors_authorizer,
};
use sdkwork_settings_service_host::SettingsServiceHost;
use sdkwork_web_axum::{WebFrameworkLayer, with_web_request_context};
use sdkwork_web_bootstrap::{ServiceRouterConfig, service_router};
use sdkwork_web_core::WebRequestContextProfile;
use tracing::info;

/// Settings HTTP 服务的应用状态。
///
/// 持有 [`SettingsServiceHost`] 的共享句柄,供路由 handler 通过 `State` 提取器访问。
/// 之所以包裹 `Arc`,是因为 axum 要求 Router 状态满足 `Clone + Send + Sync + 'static`。
#[derive(Clone)]
pub struct SettingsAppState {
    /// 配置中心服务宿主,聚合领域服务与数据库访问。
    pub host: Arc<SettingsServiceHost>,
}

impl SettingsAppState {
    /// 构造应用状态。
    pub fn new(host: Arc<SettingsServiceHost>) -> Self {
        Self { host }
    }

    /// 获取内部服务宿主句柄。
    pub fn host(&self) -> &Arc<SettingsServiceHost> {
        &self.host
    }
}

impl From<Arc<SettingsServiceHost>> for SettingsAppState {
    fn from(host: Arc<SettingsServiceHost>) -> Self {
        Self::new(host)
    }
}

/// Settings HTTP 服务的基础设施路由配置。
///
/// 使用默认配置,生产环境可通过 `.with_readiness_check(...)` 等链式 API 追加依赖探测。
pub fn settings_service_router_config() -> ServiceRouterConfig {
    ServiceRouterConfig::default()
}

/// 挂载 Settings HTTP 服务的基础设施探测路由(`/healthz`、`/readyz`、`/livez`、`/metrics`)。
///
/// 由 `sdkwork-web-bootstrap::service_router` 提供标准实现,业务层不应自行重复挂载。
pub fn mount_settings_infra_routes(router: Router, config: ServiceRouterConfig) -> Router {
    info!(target: "sdkwork_settings::web_bootstrap", "mounting settings infra routes");
    service_router(router, config)
}

/// 装配 Settings 服务的业务路由(app-api + backend-api)。
///
/// 该函数:
/// 1. 调用 [`app_api_routes`] 与 [`backend_api_routes`] 装配业务路由
/// 2. 通过 [`Arc<SettingsServiceHost>`] 作为 Router 状态
/// 3. 返回的 `Router<()>` 已附带状态,可直接与基础设施路由合并
///
/// # 调用示例
///
/// ```ignore
/// let host = Arc::new(SettingsServiceHost::from_env().await?);
/// let state = SettingsAppState::new(host.clone());
/// let business_router = create_settings_router(state);
/// let router = mount_settings_infra_routes(business_router, settings_service_router_config());
/// ```
pub fn create_settings_router(state: SettingsAppState) -> Router {
    create_settings_router_with_cors_authorizer(state, None)
}

/// Creates the Settings router with a host-specific platform CORS authority.
pub fn create_settings_router_with_cors_authorizer(
    state: SettingsAppState,
    cors_authorizer: Option<Arc<dyn PlatformCorsAuthorizer>>,
) -> Router {
    info!(target: "sdkwork_settings::web_bootstrap", "assembling settings business routes");

    let host = state.host.clone();
    let backend_routes = match cors_authorizer {
        Some(authorizer) => routes_with_platform_cors_authorizer(authorizer),
        None => backend_api_routes(),
    };
    // Route crates declare relative paths; their canonical API prefixes are
    // part of the executable mount. Manifests and OpenAPI documents already
    // contain the full paths, so omitting these nests made every settings
    // operation fall through as 404 even though it was listed in the contract.
    Router::new()
        .nest(
            sdkwork_routes_settings_app_api::APP_API_PREFIX,
            app_api_routes(),
        )
        .nest(
            sdkwork_routes_settings_backend_api::BACKEND_API_PREFIX,
            backend_routes,
        )
        .with_state(host)
}

/// 使用 IAM Web 适配器将业务路由接入标准 SDKWork 拦截链。
///
/// 该函数从环境变量解析 IAM 解析器,构造 [`WebFrameworkLayer`] 并附加 Settings 服务的
/// 路由前缀(`/app/v3/api/settings`、`/backend/v3/api/settings`)。返回的 Router 已具备
/// `WebRequestContext` 注入、租户隔离等能力。
pub async fn wrap_settings_router_with_framework(router: Router) -> Router {
    let resolver = iam_web_request_context_resolver_from_env().await;
    let layer = WebFrameworkLayer::new(resolver).with_profile(WebRequestContextProfile {
        app_api_prefix: sdkwork_routes_settings_app_api::APP_API_PREFIX.to_owned(),
        backend_api_prefix: sdkwork_routes_settings_backend_api::BACKEND_API_PREFIX.to_owned(),
        open_api_prefixes: Vec::new(),
        public_path_prefixes: sdkwork_web_bootstrap::infra_public_path_prefixes(),
        gateway_api_prefixes: Vec::new(),
        ..WebRequestContextProfile::default()
    });

    info!(target: "sdkwork_settings::web_bootstrap", "wrapped settings router with web framework layer");
    with_web_request_context(router, layer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdkwork_database_config::{DatabaseConfig, DatabaseEngine};
    use sdkwork_database_sqlx::{DatabasePool, PoolContext};
    use tower::ServiceExt;

    fn lazy_host() -> Arc<SettingsServiceHost> {
        let options = sqlx::postgres::PgConnectOptions::new()
            .host("127.0.0.1")
            .port(1)
            .username("route_test")
            .database("route_test");
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(options);
        let mut config = DatabaseConfig::default();
        config.engine = DatabaseEngine::Postgres;
        Arc::new(SettingsServiceHost::new(DatabasePool::Postgres(
            pool,
            PoolContext { config },
        )))
    }

    async fn route_status(method: &str, uri: &str) -> axum::http::StatusCode {
        let app = create_settings_router(SettingsAppState::new(lazy_host()));
        let request = axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .body(axum::body::Body::empty())
            .expect("valid request");
        app.oneshot(request)
            .await
            .expect("router response")
            .status()
    }

    #[tokio::test]
    async fn cors_operations_are_mounted_at_their_contract_paths() {
        // Without the canonical nests these exact requests return 404 before
        // reaching the handler. A mounted operation reaches request-context
        // extraction and is rejected there because this test supplies no
        // authenticated context or database.
        for (method, uri) in [
            ("GET", "/backend/v3/api/settings/system/cors/settings"),
            ("PATCH", "/backend/v3/api/settings/system/cors/settings"),
        ] {
            let status = route_status(method, uri).await;
            assert_ne!(
                axum::http::StatusCode::NOT_FOUND,
                status,
                "{method} {uri} must match the mounted CORS operation"
            );
        }
    }

    #[tokio::test]
    async fn existing_settings_surfaces_keep_their_prefixed_mounts() {
        for (method, uri) in [
            ("GET", "/backend/v3/api/settings/system_settings"),
            ("GET", "/app/v3/api/settings/preferences?namespace=general"),
        ] {
            let status = route_status(method, uri).await;
            assert_ne!(
                axum::http::StatusCode::NOT_FOUND,
                status,
                "{method} {uri} must remain mounted"
            );
        }
    }
}
