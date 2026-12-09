//! API assembly for sdkwork-settings.
//! Application bootstrap lives in `bootstrap.rs`; route inventory is in `assembly-manifest.json`.
// SDKWORK-ASSEMBLY-LIB-CUSTOM

mod bootstrap;
mod generated;

pub use bootstrap::{
    ApiAssembly, ApiAssemblyContribution, assemble_api_router, assemble_api_router_from_env,
    assemble_api_router_with_cors_authorizer, assemble_api_router_with_pool, web_module,
    web_module_with_pool, web_module_with_pool_and_cors_authorizer,
};
pub use sdkwork_routes_settings_backend_api::PlatformCorsAuthorizer;

pub fn assembly_route_count() -> usize {
    generated::ROUTE_CRATE_COUNT
}
