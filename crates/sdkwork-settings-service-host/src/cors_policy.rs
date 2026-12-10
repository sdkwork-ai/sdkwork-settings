//! Platform runtime CORS policy (CORS_SPEC.md layer 3).
//!
//! `sdkwork-settings` owns the stored policy: the exact origins and host
//! wildcards the platform edge accepts in addition to its static configuration
//! floor. Edge hosts (the platform cloud gateway, the web server, and any
//! standalone assembly host) read the row through the framework
//! `DynamicCorsPolicySource` SPI and never keep a parallel copy, so there is one
//! authority for the policy and one place an operator edits it.
//!
//! The `version` column is the change signal: an edge's periodic scan compares
//! it against the version it last applied, so a save takes effect on every
//! process without a restart or redeploy.

use chrono::{DateTime, Utc};
use sdkwork_database_sqlx::DatabasePool;
use serde::{Deserialize, Serialize};

use crate::{ServiceError, SettingsServiceHost};

/// Default environment label used when a caller does not scope the policy.
pub const DEFAULT_CORS_ENVIRONMENT: &str = "production";

/// Deployment (platform) tenant scope of the layer-3 policy row.
///
/// The policy is a deployment-wide browser boundary, not a tenant resource, so
/// every host reads and writes the same scope. Deployments that already use a
/// concrete platform tenant may set `SDKWORK_CORS_POLICY_TENANT_ID`; readers
/// fall back to `0` so the default scope always resolves.
pub const CORS_POLICY_TENANT_SCOPE_ENV: &str = "SDKWORK_CORS_POLICY_TENANT_ID";

/// PostgreSQL notification channel published after a policy write.
///
/// Edge hosts `LISTEN` on it and invalidate their process cache, so a save is
/// visible to the next request on every process instead of waiting for the TTL
/// window.
pub const CORS_POLICY_CHANGE_CHANNEL: &str = "sdkwork_cors_policy_changed";

/// Transaction-scoped advisory lock that serializes concurrent saves of one
/// `(tenant_id, environment)` row.
///
/// The key is a single `bigint` hash of the scoped name. `hashtextextended`
/// returns 64 bits, and the two-argument advisory-lock form takes `integer`
/// keys: casting that hash down with `::integer` raises `integer out of range`
/// for almost every real `(tenant, environment)` pair, which made every console
/// save carrying `expectedVersion` fail with HTTP 500 before the upsert ran.
/// The one-argument `bigint` form (PostgreSQL 9.5+) keeps the full hash and the
/// domain prefix keeps these keys disjoint from advisory locks taken elsewhere
/// in the same database.
pub const CORS_POLICY_ADVISORY_LOCK_SQL: &str =
    "SELECT pg_advisory_xact_lock(hashtextextended('sdkwork:cors_policy:' || $1 || ':' || $2, 0))";

/// Upper bound on the stored allowlist; guards the row and the per-request
/// matcher against accidental floods.
pub const MAX_CORS_ALLOWED_ORIGINS: usize = 512;

/// Longest accepted origin entry.
pub const MAX_CORS_ORIGIN_LENGTH: usize = 2048;

/// Upper bound on each header allowlist.
pub const MAX_CORS_HEADERS: usize = 128;

/// Upper bound on the preflight cache window (`Access-Control-Max-Age`).
pub const MAX_CORS_MAX_AGE_SECONDS: i32 = 86_400;

/// Methods an operator may declare. The framework's own default allowlist is a
/// superset of this set, so a stored entry can only extend or restate it.
pub const CORS_ALLOWED_METHODS: &[&str] =
    &["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"];

/// The platform CORS policy for one tenant/environment scope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorsPolicy {
    /// When true the edge accepts every origin and `allowed_origins` is ignored.
    pub allow_all_origins: bool,
    /// Exact origins and host wildcards the edge accepts.
    pub allowed_origins: Vec<String>,
    /// Extra request methods the edge accepts (merged onto the floor).
    pub allowed_methods: Vec<String>,
    /// Extra request headers the preflight accepts (merged onto the floor).
    pub allowed_headers: Vec<String>,
    /// Extra response headers exposed to the browser.
    pub expose_headers: Vec<String>,
    /// Preflight cache window; `None` keeps the edge's default.
    pub max_age_seconds: Option<i32>,
    /// Whether a preflight may opt into Private Network Access.
    pub allow_private_network: bool,
    /// Whether credential-bearing cross-origin requests are allowed.
    pub allow_credentials: bool,
    /// Monotonic row version, incremented on every write.
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

impl CorsPolicy {
    /// The policy a scope has before anyone stores one: no extra origins,
    /// credentials allowed, version 0 (never written).
    pub fn empty() -> Self {
        Self {
            allow_all_origins: false,
            allowed_origins: Vec::new(),
            allowed_methods: Vec::new(),
            allowed_headers: Vec::new(),
            expose_headers: Vec::new(),
            max_age_seconds: None,
            allow_private_network: false,
            allow_credentials: true,
            version: 0,
            updated_at: Utc::now(),
        }
    }
}

/// Normalized replacement policy requested by an operator.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCorsPolicyRequest {
    #[serde(default)]
    pub allow_all_origins: bool,
    #[serde(default)]
    pub allowed_origins: Vec<String>,
    #[serde(default)]
    pub allowed_methods: Vec<String>,
    #[serde(default)]
    pub allowed_headers: Vec<String>,
    #[serde(default)]
    pub expose_headers: Vec<String>,
    #[serde(default)]
    pub max_age_seconds: Option<i32>,
    #[serde(default)]
    pub allow_private_network: bool,
    #[serde(default = "default_true")]
    pub allow_credentials: bool,
    /// Optimistic-concurrency guard: the row version the operator edited.
    ///
    /// `None` keeps the historical last-write-wins behavior (used by tooling
    /// without a version); a value that no longer matches the stored row is
    /// rejected with a conflict so two administrators editing from different
    /// console instances cannot silently overwrite each other.
    #[serde(default, with = "sdkwork_utils_rust::serde_int64::option")]
    pub expected_version: Option<i64>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, sqlx::FromRow)]
struct CorsPolicyRow {
    allow_all_origins: bool,
    allowed_origins: sqlx::types::Json<Vec<String>>,
    allowed_methods: sqlx::types::Json<Vec<String>>,
    allowed_headers: sqlx::types::Json<Vec<String>>,
    expose_headers: sqlx::types::Json<Vec<String>>,
    max_age_seconds: Option<i32>,
    allow_private_network: bool,
    allow_credentials: bool,
    version: i64,
    updated_at: DateTime<Utc>,
}

impl From<CorsPolicyRow> for CorsPolicy {
    fn from(row: CorsPolicyRow) -> Self {
        Self {
            allow_all_origins: row.allow_all_origins,
            allowed_origins: row.allowed_origins.0,
            allowed_methods: row.allowed_methods.0,
            allowed_headers: row.allowed_headers.0,
            expose_headers: row.expose_headers.0,
            max_age_seconds: row.max_age_seconds,
            allow_private_network: row.allow_private_network,
            allow_credentials: row.allow_credentials,
            version: row.version,
            updated_at: row.updated_at,
        }
    }
}

/// Reject an allowlist entry the edge could never match.
///
/// An entry is either an exact origin (`https://app.example.com`, optionally
/// with an explicit port) or a host wildcard with a leading `*.` label. Storing
/// something the matcher cannot evaluate would silently widen or narrow the
/// edge, so validation happens before the write.
fn validate_origin(origin: &str) -> Result<(), String> {
    if origin.is_empty() {
        return Err("allowedOrigins must not contain an empty entry".to_owned());
    }
    if origin.len() > MAX_CORS_ORIGIN_LENGTH {
        return Err(format!(
            "allowedOrigins entry exceeds {MAX_CORS_ORIGIN_LENGTH} characters"
        ));
    }
    if origin.contains(char::is_whitespace) {
        return Err(format!(
            "allowedOrigins entry '{origin}' must not contain whitespace"
        ));
    }
    let lowered = origin.to_ascii_lowercase();
    let (scheme, rest) = match lowered.split_once("://") {
        Some(parts) => parts,
        None => {
            return Err(format!(
                "allowedOrigins entry '{origin}' must be an absolute origin with a scheme"
            ));
        }
    };
    if scheme != "http" && scheme != "https" {
        return Err(format!(
            "allowedOrigins entry '{origin}' must use the http or https scheme"
        ));
    }
    let authority = rest.trim_end_matches('/');
    if authority.is_empty() || authority.contains('/') {
        return Err(format!(
            "allowedOrigins entry '{origin}' must not contain a path"
        ));
    }
    let host = match authority.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => {
            if port.is_empty() || !port.chars().all(|value| value.is_ascii_digit()) {
                return Err(format!(
                    "allowedOrigins entry '{origin}' has a non-numeric port"
                ));
            }
            host
        }
        _ => authority,
    };
    let host = host.strip_prefix("*.").unwrap_or(host);
    if host.is_empty() || host.starts_with('.') || host.ends_with('.') {
        return Err(format!(
            "allowedOrigins entry '{origin}' has an invalid host"
        ));
    }
    if host
        .chars()
        .any(|value| !(value.is_ascii_alphanumeric() || value == '.' || value == '-'))
    {
        return Err(format!(
            "allowedOrigins entry '{origin}' must be a bare host, not a pattern"
        ));
    }
    Ok(())
}

/// Normalize and validate a requested policy.
///
/// Duplicates are dropped while preserving operator order, because the edge
/// evaluates the list in order and a duplicated entry adds no coverage.
pub fn normalize_update(
    request: UpdateCorsPolicyRequest,
) -> Result<UpdateCorsPolicyRequest, String> {
    for origin in &request.allowed_origins {
        validate_origin(origin)?;
    }
    if request.allowed_origins.len() > MAX_CORS_ALLOWED_ORIGINS {
        return Err(format!(
            "allowedOrigins must contain at most {MAX_CORS_ALLOWED_ORIGINS} entries"
        ));
    }
    if request.allow_all_origins && !request.allowed_origins.is_empty() {
        return Err(
            "allowedOrigins must be empty when allowAllOrigins is true; a wildcard policy makes the list unreachable"
                .to_owned(),
        );
    }

    let mut seen = std::collections::HashSet::new();
    let mut origins = Vec::with_capacity(request.allowed_origins.len());
    for origin in request.allowed_origins {
        let key = origin.to_ascii_lowercase();
        if seen.insert(key) {
            origins.push(origin);
        }
    }

    let allowed_methods = normalize_methods(request.allowed_methods)?;
    let allowed_headers = normalize_header_names(request.allowed_headers, "allowedHeaders")?;
    let expose_headers = normalize_header_names(request.expose_headers, "exposeHeaders")?;
    if let Some(max_age_seconds) = request.max_age_seconds {
        if !(0..=MAX_CORS_MAX_AGE_SECONDS).contains(&max_age_seconds) {
            return Err(format!(
                "maxAgeSeconds must be between 0 and {MAX_CORS_MAX_AGE_SECONDS}"
            ));
        }
    }
    if let Some(expected_version) = request.expected_version {
        if expected_version < 0 {
            return Err("expectedVersion must not be negative".to_owned());
        }
    }

    Ok(UpdateCorsPolicyRequest {
        allow_all_origins: request.allow_all_origins,
        allowed_origins: origins,
        allowed_methods,
        allowed_headers,
        expose_headers,
        max_age_seconds: request.max_age_seconds,
        allow_private_network: request.allow_private_network,
        allow_credentials: request.allow_credentials,
        expected_version: request.expected_version,
    })
}

/// Uppercases, validates, and de-duplicates a method list.
pub fn normalize_methods(methods: Vec<String>) -> Result<Vec<String>, String> {
    if methods.len() > CORS_ALLOWED_METHODS.len() {
        return Err(format!(
            "allowedMethods must contain at most {} entries",
            CORS_ALLOWED_METHODS.len()
        ));
    }
    let mut seen = std::collections::HashSet::new();
    let mut normalized = Vec::with_capacity(methods.len());
    for method in methods {
        let method = method.trim().to_ascii_uppercase();
        if !CORS_ALLOWED_METHODS.contains(&method.as_str()) {
            return Err(format!(
                "allowedMethods contains unsupported method '{method}'"
            ));
        }
        if seen.insert(method.clone()) {
            normalized.push(method);
        }
    }
    Ok(normalized)
}

/// Validates and de-duplicates an HTTP header-name list (case-insensitively).
///
/// `*` is a legal development wildcard; the production posture check rejects it
/// so a stored policy can never turn a credentialed production edge into a
/// wildcard header allowlist.
pub fn normalize_header_names(headers: Vec<String>, field: &str) -> Result<Vec<String>, String> {
    if headers.len() > MAX_CORS_HEADERS {
        return Err(format!(
            "{field} must contain at most {MAX_CORS_HEADERS} entries"
        ));
    }
    let mut seen = std::collections::HashSet::new();
    let mut normalized = Vec::with_capacity(headers.len());
    for header in headers {
        let header = header.trim();
        if header.is_empty() {
            return Err(format!("{field} must not contain an empty entry"));
        }
        if header.len() > 128 {
            return Err(format!("{field} entry exceeds 128 characters"));
        }
        if header != "*" && !header.bytes().all(is_http_token_byte) {
            return Err(format!(
                "{field} entry '{header}' is not a valid HTTP header name"
            ));
        }
        let key = header.to_ascii_lowercase();
        if seen.insert(key) {
            normalized.push(header.to_owned());
        }
    }
    Ok(normalized)
}

/// RFC 9110 `tchar` byte set.
fn is_http_token_byte(value: u8) -> bool {
    value.is_ascii_alphanumeric()
        || matches!(
            value,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

impl SettingsServiceHost {
    /// Read the stored CORS policy for a scope, or the empty default when none
    /// has been stored. A missing row is not an error: it means the scope runs
    /// on the static configuration floor alone.
    pub async fn retrieve_cors_policy(
        &self,
        tenant_id: &str,
        environment: &str,
    ) -> Result<CorsPolicy, ServiceError> {
        let environment = normalize_environment(environment);
        tracing::debug!(tenant_id, environment, "querying platform CORS policy");
        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let row = sqlx::query_as::<_, CorsPolicyRow>(
                    "SELECT allow_all_origins, allowed_origins, allowed_methods, allowed_headers, \
                            expose_headers, max_age_seconds, allow_private_network, \
                            allow_credentials, version, updated_at \
                     FROM stg_cors_policy WHERE tenant_id = $1 AND environment = $2",
                )
                .bind(tenant_id)
                .bind(&environment)
                .fetch_optional(pool)
                .await?;
                Ok(row.map(CorsPolicy::from).unwrap_or_else(CorsPolicy::empty))
            }
            _ => Err(ServiceError::Database(
                "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                    .to_owned(),
            )),
        }
    }

    /// Store the CORS policy for a scope.
    ///
    /// The write is a single upsert that bumps `version`, which is what every
    /// edge host observes as its change signal.
    pub async fn update_cors_policy(
        &self,
        tenant_id: &str,
        environment: &str,
        operator_id: Option<i64>,
        request: UpdateCorsPolicyRequest,
    ) -> Result<CorsPolicy, ServiceError> {
        let environment = normalize_environment(environment);
        let normalized = normalize_update(request).map_err(ServiceError::Validation)?;
        // `WEB_FRAMEWORK_SPEC.md` §12: a production-like environment must stay an
        // exact-origin allowlist. Rejecting the wildcard here keeps the console
        // from storing a policy the edge would have to downgrade (or, worse,
        // honor).
        validate_environment_posture(&environment, &normalized)
            .map_err(ServiceError::Validation)?;
        let id = self.next_id()?;
        tracing::info!(
            tenant_id,
            environment,
            origins = normalized.allowed_origins.len(),
            allow_all_origins = normalized.allow_all_origins,
            "storing platform CORS policy"
        );

        match &self.pool {
            DatabasePool::Postgres(pool, _) => {
                let mut transaction = pool.begin().await?;
                // Optimistic concurrency: lock the row for the duration of the
                // transaction and reject a save whose base version is stale.
                // Without this, two administrators on different console
                // instances would silently overwrite each other in a cluster.
                if let Some(expected_version) = normalized.expected_version {
                    // Row locks cannot serialize the first insert: when no row
                    // exists, `SELECT ... FOR UPDATE` locks nothing and two
                    // expectedVersion=0 transactions can both pass. A
                    // transaction-scoped advisory key covers the missing-row
                    // gap as well as every later update, across all gateway
                    // replicas sharing the same PostgreSQL primary.
                    sqlx::query(CORS_POLICY_ADVISORY_LOCK_SQL)
                        .bind(tenant_id)
                        .bind(&environment)
                        .execute(&mut *transaction)
                        .await?;
                    let current = sqlx::query_scalar::<_, i64>(
                        "SELECT version FROM stg_cors_policy \
                         WHERE tenant_id = $1 AND environment = $2 FOR UPDATE",
                    )
                    .bind(tenant_id)
                    .bind(&environment)
                    .fetch_optional(&mut *transaction)
                    .await?
                    .unwrap_or(0);
                    if current != expected_version {
                        transaction.rollback().await?;
                        return Err(ServiceError::Conflict);
                    }
                }
                let row = sqlx::query_as::<_, CorsPolicyRow>(
                    "INSERT INTO stg_cors_policy \
                       (id, tenant_id, environment, allow_all_origins, allowed_origins, \
                        allowed_methods, allowed_headers, expose_headers, max_age_seconds, \
                        allow_private_network, allow_credentials, version, created_by, updated_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 1, $12, $12) \
                     ON CONFLICT (tenant_id, environment) DO UPDATE SET \
                       allow_all_origins = EXCLUDED.allow_all_origins, \
                       allowed_origins = EXCLUDED.allowed_origins, \
                       allowed_methods = EXCLUDED.allowed_methods, \
                       allowed_headers = EXCLUDED.allowed_headers, \
                       expose_headers = EXCLUDED.expose_headers, \
                       max_age_seconds = EXCLUDED.max_age_seconds, \
                       allow_private_network = EXCLUDED.allow_private_network, \
                       allow_credentials = EXCLUDED.allow_credentials, \
                       version = stg_cors_policy.version + 1, \
                       updated_at = (NOW() AT TIME ZONE 'UTC'), \
                       updated_by = EXCLUDED.updated_by \
                     RETURNING allow_all_origins, allowed_origins, allowed_methods, allowed_headers, \
                               expose_headers, max_age_seconds, allow_private_network, \
                               allow_credentials, version, updated_at",
                )
                .bind(id)
                .bind(tenant_id)
                .bind(&environment)
                .bind(normalized.allow_all_origins)
                .bind(sqlx::types::Json(normalized.allowed_origins))
                .bind(sqlx::types::Json(normalized.allowed_methods))
                .bind(sqlx::types::Json(normalized.allowed_headers))
                .bind(sqlx::types::Json(normalized.expose_headers))
                .bind(normalized.max_age_seconds)
                .bind(normalized.allow_private_network)
                .bind(normalized.allow_credentials)
                .bind(operator_id)
                .fetch_one(&mut *transaction)
                .await?;
                let policy = CorsPolicy::from(row);
                // Publish the change signal in the same transaction. PostgreSQL
                // delivers `pg_notify` only after the commit, so a listener can
                // never read the old row in response to the notification, and a
                // rolled-back save never emits one.
                sqlx::query("SELECT pg_notify($1, $2)")
                    .bind(CORS_POLICY_CHANGE_CHANNEL)
                    .bind(policy.version.to_string())
                    .execute(&mut *transaction)
                    .await?;
                transaction.commit().await?;
                Ok(policy)
            }
            _ => Err(ServiceError::Database(
                "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                    .to_owned(),
            )),
        }
    }
}

/// Normalize an environment label.
///
/// An unset scope resolves from the shared `SDKWORK_ENVIRONMENT` projection
/// (`WEB_FRAMEWORK_SPEC.md` §12: embedded dependency routers resolve the host's
/// lifecycle through the shared projection), then falls back to `production`.
pub fn normalize_environment(environment: &str) -> String {
    let trimmed = environment.trim();
    if trimmed.is_empty() {
        let projected = std::env::var("SDKWORK_ENVIRONMENT").unwrap_or_default();
        let projected = projected.trim().to_ascii_lowercase();
        if projected.is_empty() {
            return DEFAULT_CORS_ENVIRONMENT.to_owned();
        }
        return canonical_lifecycle_environment(&projected);
    }
    canonical_lifecycle_environment(trimmed)
}

/// Maps the recognized spellings of a lifecycle environment onto the five
/// names the console edits, so a writer and a reader cannot disagree on the
/// row key because one used `prod` and the other `production`.
#[must_use]
pub fn canonical_lifecycle_environment(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "dev" | "development" => "development",
        "test" | "testing" => "test",
        "staging" | "stage" => "staging",
        "demo" => "demo",
        "prod" | "production" | "live" => "production",
        other => other,
    }
    .to_owned()
}

/// Returns whether `environment` gets the production CORS posture.
///
/// Staging is production-like: a staging console is a real browser surface with
/// real credentials, so a wildcard there is the same defect as one in
/// production.
#[must_use]
pub fn cors_environment_is_production_like(environment: &str) -> bool {
    matches!(environment, "staging" | "production")
}

/// Rejects a wildcard policy in a production-like environment
/// (`WEB_FRAMEWORK_SPEC.md` §12: production remains an exact-origin allowlist).
pub fn validate_environment_posture(
    environment: &str,
    request: &UpdateCorsPolicyRequest,
) -> Result<(), String> {
    if request.allow_all_origins && cors_environment_is_production_like(environment) {
        return Err("allowAllOrigins is not permitted in a production-like environment".to_owned());
    }
    // `WEB_FRAMEWORK_SPEC.md` §12: production keeps an explicit header
    // allowlist; `*` is a development wildcard only.
    if cors_environment_is_production_like(environment) {
        for (field, headers) in [
            ("allowedHeaders", &request.allowed_headers),
            ("exposeHeaders", &request.expose_headers),
        ] {
            if headers.iter().any(|header| header == "*") {
                return Err(format!(
                    "{field} must not contain '*' in a production-like environment"
                ));
            }
        }
    }
    Ok(())
}

/// Returns the deployment scope every layer-3 writer and reader must use.
#[must_use]
pub fn cors_policy_tenant_scope() -> String {
    let configured = std::env::var(CORS_POLICY_TENANT_SCOPE_ENV).unwrap_or_default();
    let configured = configured.trim();
    if configured.is_empty() {
        "0".to_owned()
    } else {
        configured.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The admin console (and every generated SDK) sends `int64` fields as
    /// decimal strings per API_SPEC §13.6. A plain `i64` field would reject
    /// `"2"` with 40002 before the handler runs, so the save path never
    /// executed; this pins the wire shape.
    #[test]
    fn update_request_accepts_the_int64_string_expected_version() {
        let request: UpdateCorsPolicyRequest = serde_json::from_str(
            r#"{
                "allowAllOrigins": false,
                "allowedOrigins": ["https://app.example.com"],
                "allowedMethods": ["GET", "PATCH"],
                "allowedHeaders": ["x-trace-id"],
                "exposeHeaders": ["etag"],
                "maxAgeSeconds": 600,
                "allowPrivateNetwork": true,
                "allowCredentials": true,
                "expectedVersion": "2"
            }"#,
        )
        .expect("the int64 string expectedVersion must parse");
        assert_eq!(Some(2), request.expected_version);
        assert_eq!(
            vec!["GET".to_owned(), "PATCH".to_owned()],
            request.allowed_methods
        );
        assert_eq!(Some(600), request.max_age_seconds);
        assert!(
            serde_json::from_str::<UpdateCorsPolicyRequest>(
                r#"{"expectedVersion": "not-a-number"}"#
            )
            .is_err()
        );
    }

    /// The response carries `version` as an int64 string for the same reason.
    #[test]
    fn policy_version_serializes_as_an_int64_string() {
        let value = serde_json::to_value(CorsPolicy::empty()).expect("serialize policy");
        assert_eq!(serde_json::json!("0"), value["version"]);
    }

    fn request(origins: &[&str], allow_all: bool, credentials: bool) -> UpdateCorsPolicyRequest {
        UpdateCorsPolicyRequest {
            allow_all_origins: allow_all,
            allowed_origins: origins.iter().map(|value| (*value).to_owned()).collect(),
            allowed_methods: Vec::new(),
            allowed_headers: Vec::new(),
            expose_headers: Vec::new(),
            max_age_seconds: None,
            allow_private_network: false,
            allow_credentials: credentials,
            expected_version: None,
        }
    }

    #[test]
    fn empty_policy_is_the_unconfigured_default() {
        let policy = CorsPolicy::empty();
        assert!(!policy.allow_all_origins);
        assert!(policy.allowed_origins.is_empty());
        assert!(policy.allow_credentials);
        assert_eq!(policy.version, 0);
    }

    #[test]
    fn accepts_exact_origins_host_wildcards_and_ports() {
        let normalized = normalize_update(request(
            &[
                "https://app.sdkwork.com",
                "https://*.admin.sdkwork.com",
                "http://localhost:5173",
            ],
            false,
            true,
        ))
        .expect("valid origins");
        assert_eq!(normalized.allowed_origins.len(), 3);
    }

    #[test]
    fn rejects_entries_the_edge_could_not_match() {
        for bad in [
            "",
            "app.sdkwork.com",
            "ftp://app.sdkwork.com",
            "https://app.sdkwork.com/path",
            "https://app.sdkwork.com port",
            "https://*.sdkwork.com:notaport",
            "https://",
            "https://app.sdkwork.com.",
        ] {
            let error = normalize_update(request(&[bad], false, true))
                .expect_err("must reject invalid origin");
            assert!(!error.is_empty(), "{bad:?} must produce a message");
        }
    }

    #[test]
    fn rejects_a_wildcard_policy_that_also_carries_an_allowlist() {
        let error = normalize_update(request(&["https://app.sdkwork.com"], true, true))
            .expect_err("wildcard plus list is contradictory");
        assert!(error.contains("allowAllOrigins"));
    }

    #[test]
    fn deduplicates_origins_case_insensitively_preserving_order() {
        let normalized = normalize_update(request(
            &[
                "https://App.sdkwork.com",
                "https://b.sdkwork.com",
                "https://app.SDKWORK.com",
            ],
            false,
            true,
        ))
        .expect("valid origins");
        assert_eq!(
            normalized.allowed_origins,
            vec![
                "https://App.sdkwork.com".to_owned(),
                "https://b.sdkwork.com".to_owned()
            ]
        );
    }

    #[test]
    fn environment_defaults_to_production_when_unset() {
        assert_eq!("production", normalize_environment("  "));
        assert_eq!("development", normalize_environment(" DEV "));
    }

    #[test]
    fn lifecycle_labels_are_canonicalized_for_the_row_key() {
        assert_eq!("production", canonical_lifecycle_environment("prod"));
        assert_eq!("production", canonical_lifecycle_environment("Live"));
        assert_eq!("development", canonical_lifecycle_environment("dev"));
        assert_eq!("staging", canonical_lifecycle_environment("stage"));
        assert_eq!("test", canonical_lifecycle_environment(" testing "));
    }

    #[test]
    fn production_like_environments_reject_a_wildcard_policy() {
        for environment in ["production", "staging"] {
            assert!(
                validate_environment_posture(environment, &request(&[], true, true)).is_err(),
                "{environment} must reject allowAllOrigins"
            );
            assert!(validate_environment_posture(environment, &request(&[], false, true)).is_ok());
        }
        assert!(validate_environment_posture("development", &request(&[], true, true)).is_ok());
        assert!(validate_environment_posture("test", &request(&[], true, true)).is_ok());
    }

    #[test]
    fn production_like_environments_reject_wildcard_headers() {
        let mut wildcard = request(&[], false, true);
        wildcard.allowed_headers = vec!["*".to_owned()];
        for environment in ["production", "staging"] {
            assert!(
                validate_environment_posture(environment, &wildcard).is_err(),
                "{environment} must reject a wildcard header allowlist"
            );
        }
        assert!(validate_environment_posture("development", &wildcard).is_ok());
    }

    #[test]
    fn normalizes_methods_and_header_lists() {
        let methods = normalize_methods(vec![
            "get".to_owned(),
            " Post ".to_owned(),
            "GET".to_owned(),
        ])
        .expect("valid methods");
        assert_eq!(vec!["GET".to_owned(), "POST".to_owned()], methods);
        assert!(normalize_methods(vec!["TRACE".to_owned()]).is_err());

        let headers = normalize_header_names(
            vec![
                "X-Custom".to_owned(),
                "x-custom".to_owned(),
                "content-type".to_owned(),
            ],
            "allowedHeaders",
        )
        .expect("valid headers");
        assert_eq!(
            vec!["X-Custom".to_owned(), "content-type".to_owned()],
            headers
        );
        assert!(normalize_header_names(vec!["bad header".to_owned()], "allowedHeaders").is_err());
        assert!(normalize_header_names(vec![String::new()], "allowedHeaders").is_err());
    }

    #[test]
    fn rejects_an_out_of_range_preflight_max_age() {
        let mut payload = request(&[], false, true);
        payload.max_age_seconds = Some(MAX_CORS_MAX_AGE_SECONDS + 1);
        assert!(normalize_update(payload).is_err());

        let mut payload = request(&[], false, true);
        payload.max_age_seconds = Some(600);
        let normalized = normalize_update(payload).expect("valid max age");
        assert_eq!(Some(600), normalized.max_age_seconds);
    }

    /// The advisory lock key must stay a full 64-bit hash.
    ///
    /// `pg_advisory_xact_lock(integer, integer)` cannot take a
    /// `hashtextextended` result directly: the cast down to `integer` raises
    /// `integer out of range` for almost every `(tenant, environment)` pair,
    /// which turned the concurrency guard into a 500 on every console save that
    /// carries `expectedVersion`.
    #[test]
    fn cors_policy_advisory_lock_uses_the_64_bit_key_form() {
        assert!(
            CORS_POLICY_ADVISORY_LOCK_SQL.contains("pg_advisory_xact_lock(hashtextextended("),
            "unexpected advisory lock statement: {CORS_POLICY_ADVISORY_LOCK_SQL}"
        );
        assert!(
            !CORS_POLICY_ADVISORY_LOCK_SQL.contains("::integer"),
            "hashtextextended returns bigint; a downcast to integer overflows: {CORS_POLICY_ADVISORY_LOCK_SQL}"
        );
        for parameter in ["$1", "$2"] {
            assert!(
                CORS_POLICY_ADVISORY_LOCK_SQL.contains(parameter),
                "advisory lock statement must bind {parameter}: {CORS_POLICY_ADVISORY_LOCK_SQL}"
            );
        }
    }

    /// Writer-side live test: the operator save commits the row **and** publishes
    /// the change notification every edge instance listens for.
    ///
    /// Ignored by default; run it against a PostgreSQL database:
    ///
    /// ```text
    /// SDKWORK_CORS_SMOKE_DATABASE_URL=postgres://user:pass@127.0.0.1:5432/db \
    ///   cargo test -p sdkwork-settings-service-host --lib cors_policy \
    ///   admin_save_commits_and_publishes_the_change_notification -- --ignored
    /// ```
    #[tokio::test]
    #[ignore = "requires SDKWORK_CORS_SMOKE_DATABASE_URL"]
    async fn admin_save_commits_and_publishes_the_change_notification() {
        use sdkwork_database_config::DatabaseConfig;
        use sdkwork_database_sqlx::{DatabasePool, PoolContext};
        use sqlx::postgres::{PgConnectOptions, PgListener, PgPoolOptions};

        let url = std::env::var("SDKWORK_CORS_SMOKE_DATABASE_URL")
            .expect("SDKWORK_CORS_SMOKE_DATABASE_URL must point at a PostgreSQL database");
        let options: PgConnectOptions = url.parse().expect("valid PostgreSQL URL");
        let options = options.options([("search_path", "cors_smoke")]);
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .expect("connect");
        sqlx::query("CREATE SCHEMA IF NOT EXISTS cors_smoke")
            .execute(&pool)
            .await
            .expect("create schema");
        // A previous probe may have created the table without the audit columns;
        // this schema is test-only, so recreate it with the shipping shape.
        sqlx::query("DROP TABLE IF EXISTS cors_smoke.stg_cors_policy")
            .execute(&pool)
            .await
            .expect("drop previous table");
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS cors_smoke.stg_cors_policy (\
               id BIGINT PRIMARY KEY, tenant_id TEXT NOT NULL, environment TEXT NOT NULL, \
               allow_all_origins BOOLEAN NOT NULL DEFAULT FALSE, \
               allowed_origins JSONB NOT NULL DEFAULT '[]'::jsonb, \
               allowed_methods JSONB NOT NULL DEFAULT '[]'::jsonb, \
               allowed_headers JSONB NOT NULL DEFAULT '[]'::jsonb, \
               expose_headers JSONB NOT NULL DEFAULT '[]'::jsonb, \
               max_age_seconds INTEGER, \
               allow_private_network BOOLEAN NOT NULL DEFAULT FALSE, \
               allow_credentials BOOLEAN NOT NULL DEFAULT TRUE, \
               version BIGINT NOT NULL DEFAULT 1, \
               created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), \
               updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), \
               created_by BIGINT, updated_by BIGINT, \
               UNIQUE (tenant_id, environment))",
        )
        .execute(&pool)
        .await
        .expect("create table");
        sqlx::query("DELETE FROM cors_smoke.stg_cors_policy")
            .execute(&pool)
            .await
            .expect("clear rows");

        let mut listener = PgListener::connect_with(&pool)
            .await
            .expect("connect listener");
        listener
            .listen(CORS_POLICY_CHANGE_CHANNEL)
            .await
            .expect("LISTEN");

        let host = crate::SettingsServiceHost::new(DatabasePool::Postgres(
            pool.clone(),
            PoolContext {
                config: DatabaseConfig::default(),
            },
        ));
        let mut payload = request(&["https://a.example.com"], false, true);
        payload.allowed_methods = vec!["GET".to_owned(), "POST".to_owned()];
        payload.allowed_headers = vec!["x-partner".to_owned()];
        payload.expose_headers = vec!["x-trace-id".to_owned()];
        payload.max_age_seconds = Some(7200);
        payload.allow_private_network = true;
        let first = host
            .update_cors_policy("0", "production", Some(7), payload)
            .await
            .expect("first save");
        assert_eq!(1, first.version);
        assert_eq!(
            vec!["GET".to_owned(), "POST".to_owned()],
            first.allowed_methods
        );
        assert_eq!(vec!["x-partner".to_owned()], first.allowed_headers);
        assert_eq!(vec!["x-trace-id".to_owned()], first.expose_headers);
        assert_eq!(Some(7200), first.max_age_seconds);
        assert!(first.allow_private_network);
        let notification = listener.recv().await.expect("first notification");
        assert_eq!(CORS_POLICY_CHANGE_CHANNEL, notification.channel());
        assert_eq!("1", notification.payload());

        // A lifecycle spelling must resolve to the same row key, so the second
        // save bumps the same version instead of inserting an alias row.
        let second = host
            .update_cors_policy(
                "0",
                "PROD",
                Some(7),
                request(&["https://b.example.com"], false, true),
            )
            .await
            .expect("second save");
        assert_eq!(2, second.version);
        let notification = listener.recv().await.expect("second notification");
        assert_eq!("2", notification.payload());

        // A console instance that loaded version 1 must not overwrite version 2.
        let mut stale = request(&["https://c.example.com"], false, true);
        stale.expected_version = Some(1);
        let conflict = host
            .update_cors_policy("0", "production", Some(7), stale)
            .await;
        assert!(
            matches!(conflict, Err(crate::ServiceError::Conflict)),
            "a stale base version must be rejected, got {conflict:?}"
        );
        let no_notification =
            tokio::time::timeout(std::time::Duration::from_millis(300), listener.recv()).await;
        assert!(
            no_notification.is_err(),
            "a rejected save must not publish a change notification"
        );

        let mut current = request(&["https://c.example.com"], false, true);
        current.expected_version = Some(2);
        let third = host
            .update_cors_policy("0", "production", Some(7), current)
            .await
            .expect("current base version saves");
        assert_eq!(3, third.version);
        assert_eq!(
            "3",
            listener.recv().await.expect("third notification").payload()
        );
    }

    /// Migration verification against a real database.
    ///
    /// Proves that `database/migrations/postgres/0001..0002` actually materialize
    /// the complete policy table on a fresh deployment — a checksum-skipped or
    /// malformed migration would leave the store absent and silently pin every
    /// edge to its static floor.
    ///
    /// ```text
    /// SDKWORK_CORS_MIGRATION_DATABASE_URL=postgres://user@host/db \
    /// SDKWORK_DATABASE_SCHEMA=<schema> \
    ///   cargo test -p sdkwork-settings-service-host --lib cors_policy \
    ///   migrated_schema_contains_the_complete_policy_columns -- --ignored
    /// ```
    #[tokio::test]
    #[ignore = "requires SDKWORK_CORS_MIGRATION_DATABASE_URL"]
    async fn migrated_schema_contains_the_complete_policy_columns() {
        use sqlx::postgres::PgPoolOptions;

        let url = std::env::var("SDKWORK_CORS_MIGRATION_DATABASE_URL")
            .expect("SDKWORK_CORS_MIGRATION_DATABASE_URL must point at a migrated database");
        let schema =
            std::env::var("SDKWORK_DATABASE_SCHEMA").unwrap_or_else(|_| "public".to_owned());
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(&url)
            .await
            .expect("connect");
        let columns: Vec<(String, String)> = sqlx::query_as(
            "SELECT table_schema, column_name FROM information_schema.columns \
             WHERE table_name = 'stg_cors_policy'",
        )
        .fetch_all(&pool)
        .await
        .expect("read information_schema");

        for required in [
            "id",
            "tenant_id",
            "environment",
            "allow_all_origins",
            "allowed_origins",
            "allowed_methods",
            "allowed_headers",
            "expose_headers",
            "max_age_seconds",
            "allow_private_network",
            "allow_credentials",
            "version",
            "updated_at",
        ] {
            assert!(
                columns
                    .iter()
                    .any(|(table_schema, column)| table_schema == &schema && column == required),
                "stg_cors_policy is missing column `{required}`; found {columns:?}"
            );
        }
    }
}
