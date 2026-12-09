//! Gateway bootstrap for sdkwork-settings.
//!
//! The assembly exports the indivisible `ApiAssemblyContribution` contract
//! (API_ASSEMBLY_SPEC.md §4): the executable business router, the combined
//! route manifest inventory, the derived OpenAPI document, the permission
//! catalog, domain context injectors, and the readiness check.
//!
//! The assembly owns Settings service construction (database bootstrap, pool,
//! service host, app state); the thin standalone gateway consumes
//! `assemble_api_router_from_env` and projects `.router`
//! (API_ASSEMBLY_SPEC §6.1).

use sdkwork_web_bootstrap::WebModule;
use std::sync::Arc;

use sdkwork_database_sqlx::DatabasePool;
use sdkwork_routes_settings_backend_api::PlatformCorsAuthorizer;
use sdkwork_settings_database_host::bootstrap_settings_database_from_env;
use sdkwork_settings_service_host::SettingsServiceHost;
use sdkwork_settings_web_bootstrap::{
    SettingsAppState, create_settings_router_with_cors_authorizer,
    wrap_settings_router_with_framework,
};
use sdkwork_web_contract::{HttpMethod, HttpRoute};
use sdkwork_web_core::HttpRouteManifest;

pub use sdkwork_web_bootstrap::ApiAssemblyContribution;

pub type ApiAssembly = ApiAssemblyContribution;

/// app-api route inventory, aligned with
/// `apis/app-api/settings/sdkwork-settings-app-api.openapi.json`.
const APP_API_ROUTES: &[HttpRoute] = &[
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/app/v3/api/settings/preferences",
        "settings",
        "preferences.list",
    )
    .with_required_permission("iam:self"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/app/v3/api/settings/preferences/{namespace}",
        "settings",
        "preferences.entries.list",
    )
    .with_required_permission("iam:self"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/app/v3/api/settings/preferences/{namespace}/{key}",
        "settings",
        "preferences.entries.retrieve",
    )
    .with_required_permission("iam:self"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/app/v3/api/settings/preferences/{namespace}/{key}",
        "settings",
        "preferences.entries.update",
    )
    .with_required_permission("iam:self"),
    HttpRoute::dual_token(
        HttpMethod::Delete,
        "/app/v3/api/settings/preferences/{namespace}/{key}",
        "settings",
        "preferences.entries.delete",
    )
    .with_required_permission("iam:self"),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/app/v3/api/settings/preferences/bulk_update",
        "settings",
        "preferences.bulkUpdate",
    )
    .with_required_permission("iam:self"),
];

/// backend-api route inventory, aligned with
/// `apis/backend-api/settings/sdkwork-settings-backend-api.openapi.json`.
const BACKEND_API_ROUTES: &[HttpRoute] = &[
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/settings/tenant_configs",
        "settings",
        "tenantConfigs.list",
    )
    .with_required_permission("iam:tenant:admin"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/settings/tenant_configs/{namespace}/{key}",
        "settings",
        "tenantConfigs.retrieve",
    )
    .with_required_permission("iam:tenant:admin"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/settings/tenant_configs/{namespace}/{key}",
        "settings",
        "tenantConfigs.update",
    )
    .with_required_permission("iam:tenant:admin"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/settings/system_settings",
        "settings",
        "systemSettings.list",
    )
    .with_required_permission("iam:system:admin"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/settings/system_settings/{namespace}/{key}",
        "settings",
        "systemSettings.retrieve",
    )
    .with_required_permission("iam:system:admin"),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/backend/v3/api/settings/system_settings/{namespace}/{key}",
        "settings",
        "systemSettings.update",
    )
    .with_required_permission("iam:system:admin"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/settings/revisions",
        "settings",
        "revisions.list",
    )
    .with_required_permission("iam:tenant:admin"),
    // Platform runtime CORS policy (CORS_SPEC.md §2 layer 3). The router mounts
    // these operations through `sdkwork_routes_settings_backend_api::routes`;
    // the assembly manifest must declare them too, otherwise the framework's
    // request-context stage rejects the path as `route-not-in-manifest` before
    // the handler runs.
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/settings/system/cors/settings",
        "settings",
        "system.cors.settings.retrieve",
    )
    .with_required_permission("iam:system:admin"),
    HttpRoute::dual_token(
        HttpMethod::Patch,
        "/backend/v3/api/settings/system/cors/settings",
        "settings",
        "system.cors.settings.update",
    )
    .with_required_permission("iam:system:admin"),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/backend/v3/api/settings/enterprise_admin/preferences",
        "enterpriseAdmin",
        "preferences.retrieve",
    )
    .with_required_permission("enterprise.settings.read"),
    HttpRoute::dual_token(
        HttpMethod::Patch,
        "/backend/v3/api/settings/enterprise_admin/preferences",
        "enterpriseAdmin",
        "preferences.update",
    )
    .with_required_permission("enterprise.settings.update"),
];

fn combined_route_manifest() -> HttpRouteManifest {
    let mut routes = Vec::new();
    routes.extend_from_slice(APP_API_ROUTES);
    routes.extend_from_slice(BACKEND_API_ROUTES);
    HttpRouteManifest::from_owned_routes(routes)
}

pub async fn assemble_api_router(state: SettingsAppState) -> Result<ApiAssembly, String> {
    assemble_api_router_with_cors_authorizer(state, None).await
}

/// Assembles Settings with a host-specific authority for platform CORS.
pub async fn assemble_api_router_with_cors_authorizer(
    state: SettingsAppState,
    cors_authorizer: Option<Arc<dyn PlatformCorsAuthorizer>>,
) -> Result<ApiAssembly, String> {
    let router = create_settings_router_with_cors_authorizer(state, cors_authorizer);
    let router = wrap_settings_router_with_framework(router).await;
    ApiAssemblyContribution::from_manifest(
        "sdkwork-settings",
        "SDKWork Settings API",
        router,
        combined_route_manifest(),
        Vec::new(),
        Arc::new(sdkwork_web_bootstrap::AlwaysReady),
    )
}

/// Boots the Settings service (database bootstrap, pool, service host, app
/// state) from `SDKWORK_DATABASE_*` environment, then assembles the business
/// router contribution. The thin standalone gateway calls only this entry and
/// projects `.router` (API_ASSEMBLY_SPEC §6.1).
pub async fn assemble_api_router_from_env() -> Result<ApiAssembly, String> {
    let db_host = bootstrap_settings_database_from_env()
        .await
        .map_err(|error| format!("Settings 数据库引导失败: {error}"))?;
    assemble_api_router_with_pool(db_host.pool().clone()).await
}

/// Assembles Settings over a pool owned by the selected host.
///
/// The cloud gateway already bootstraps every enabled database module and
/// owns the process-shared PostgreSQL pool. Creating a second pool from the
/// process environment here would ignore that topology and could leave the
/// settings handlers connected to a different database/schema than the
/// gateway's policy reader and migration runner.
pub async fn assemble_api_router_with_pool(pool: DatabasePool) -> Result<ApiAssembly, String> {
    let host = Arc::new(SettingsServiceHost::new(pool));
    let state = SettingsAppState::new(host);
    assemble_api_router(state).await
}

/// Canonical Web Module definition for this application
/// (API_ASSEMBLY_SPEC §4.1.1): the complete HTTP surface — every route,
/// manifest, and OpenAPI document of this owner — as one installable module.
pub async fn web_module() -> Result<WebModule, String> {
    Ok(WebModule::from_contribution(
        assemble_api_router_from_env().await?,
    ))
}

/// Canonical module entrypoint for an embedded host with a shared pool.
pub async fn web_module_with_pool(pool: DatabasePool) -> Result<WebModule, String> {
    web_module_with_pool_and_optional_authorizer(pool, None).await
}

/// Embedded-host entrypoint with shared persistence and platform CORS authority.
pub async fn web_module_with_pool_and_cors_authorizer(
    pool: DatabasePool,
    cors_authorizer: Arc<dyn PlatformCorsAuthorizer>,
) -> Result<WebModule, String> {
    web_module_with_pool_and_optional_authorizer(pool, Some(cors_authorizer)).await
}

async fn web_module_with_pool_and_optional_authorizer(
    pool: DatabasePool,
    cors_authorizer: Option<Arc<dyn PlatformCorsAuthorizer>>,
) -> Result<WebModule, String> {
    let host = Arc::new(SettingsServiceHost::new(pool));
    let state = SettingsAppState::new(host);
    Ok(WebModule::from_contribution(
        assemble_api_router_with_cors_authorizer(state, cors_authorizer).await?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP_OPENAPI: &str =
        include_str!("../../../apis/app-api/settings/sdkwork-settings-app-api.openapi.json");
    const BACKEND_OPENAPI: &str = include_str!(
        "../../../apis/backend-api/settings/sdkwork-settings-backend-api.openapi.json"
    );

    fn contract_paths(document: &str) -> Vec<String> {
        let value: serde_json::Value =
            serde_json::from_str(document).expect("authority OpenAPI parses");
        value["paths"]
            .as_object()
            .expect("authority OpenAPI carries paths")
            .keys()
            .cloned()
            .collect()
    }

    /// The router mounts more operations than the contract used to list: a
    /// mounted route that is absent from the assembly manifest is rejected by
    /// the framework's request-context stage as `route-not-in-manifest`
    /// (40401), which is exactly how `/admin/cors` failed in production.
    #[test]
    fn assembly_manifest_declares_every_contract_path() {
        let manifest = combined_route_manifest();
        let declared: std::collections::HashSet<&str> =
            manifest.routes().iter().map(|route| route.path).collect();
        for document in [APP_OPENAPI, BACKEND_OPENAPI] {
            for path in contract_paths(document) {
                assert!(
                    declared.contains(path.as_str()),
                    "assembly manifest is missing contract path `{path}`; a mounted route absent \
                     from the manifest is rejected as route-not-in-manifest at the framework boundary"
                );
            }
        }
    }

    #[test]
    fn manifest_declares_the_platform_cors_policy_operations() {
        let manifest = combined_route_manifest();
        let routes = manifest.routes();
        let cors_path = "/backend/v3/api/settings/system/cors/settings";
        let mut operations: Vec<&str> = routes
            .iter()
            .filter(|route| route.path == cors_path)
            .map(|route| route.operation_id)
            .collect();
        operations.sort_unstable();
        assert_eq!(
            vec![
                "system.cors.settings.retrieve",
                "system.cors.settings.update"
            ],
            operations
        );
        for route in routes.iter().filter(|route| route.path == cors_path) {
            assert_eq!(Some("iam:system:admin"), route.required_permission);
        }
    }
}
