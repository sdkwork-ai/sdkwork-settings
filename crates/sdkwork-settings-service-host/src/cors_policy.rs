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

/// Upper bound on the stored allowlist; guards the row and the per-request
/// matcher against accidental floods.
pub const MAX_CORS_ALLOWED_ORIGINS: usize = 512;

/// Longest accepted origin entry.
pub const MAX_CORS_ORIGIN_LENGTH: usize = 2048;

/// The platform CORS policy for one tenant/environment scope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorsPolicy {
    /// When true the edge accepts every origin and `allowed_origins` is ignored.
    pub allow_all_origins: bool,
    /// Exact origins and host wildcards the edge accepts.
    pub allowed_origins: Vec<String>,
    /// Whether credential-bearing cross-origin requests are allowed.
    pub allow_credentials: bool,
    /// Monotonic row version, incremented on every write.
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
    #[serde(default = "default_true")]
    pub allow_credentials: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, sqlx::FromRow)]
struct CorsPolicyRow {
    allow_all_origins: bool,
    allowed_origins: sqlx::types::Json<Vec<String>>,
    allow_credentials: bool,
    version: i64,
    updated_at: DateTime<Utc>,
}

impl From<CorsPolicyRow> for CorsPolicy {
    fn from(row: CorsPolicyRow) -> Self {
        Self {
            allow_all_origins: row.allow_all_origins,
            allowed_origins: row.allowed_origins.0,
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
        return Err(format!("allowedOrigins entry '{origin}' must not contain whitespace"));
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
        return Err(format!("allowedOrigins entry '{origin}' has an invalid host"));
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

    Ok(UpdateCorsPolicyRequest {
        allow_all_origins: request.allow_all_origins,
        allowed_origins: origins,
        allow_credentials: request.allow_credentials,
    })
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
                    "SELECT allow_all_origins, allowed_origins, allow_credentials, version, updated_at \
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
                let row = sqlx::query_as::<_, CorsPolicyRow>(
                    "INSERT INTO stg_cors_policy \
                       (id, tenant_id, environment, allow_all_origins, allowed_origins, \
                        allow_credentials, version, created_by, updated_by) \
                     VALUES ($1, $2, $3, $4, $5, $6, 1, $7, $7) \
                     ON CONFLICT (tenant_id, environment) DO UPDATE SET \
                       allow_all_origins = EXCLUDED.allow_all_origins, \
                       allowed_origins = EXCLUDED.allowed_origins, \
                       allow_credentials = EXCLUDED.allow_credentials, \
                       version = stg_cors_policy.version + 1, \
                       updated_at = (NOW() AT TIME ZONE 'UTC'), \
                       updated_by = EXCLUDED.updated_by \
                     RETURNING allow_all_origins, allowed_origins, allow_credentials, version, updated_at",
                )
                .bind(id)
                .bind(tenant_id)
                .bind(&environment)
                .bind(normalized.allow_all_origins)
                .bind(sqlx::types::Json(normalized.allowed_origins))
                .bind(normalized.allow_credentials)
                .bind(operator_id)
                .fetch_one(pool)
                .await?;
                Ok(CorsPolicy::from(row))
            }
            _ => Err(ServiceError::Database(
                "settings service requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                    .to_owned(),
            )),
        }
    }
}

/// Normalize an environment label; an unset scope falls back to production.
fn normalize_environment(environment: &str) -> String {
    let trimmed = environment.trim();
    if trimmed.is_empty() {
        DEFAULT_CORS_ENVIRONMENT.to_owned()
    } else {
        trimmed.to_ascii_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(origins: &[&str], allow_all: bool, credentials: bool) -> UpdateCorsPolicyRequest {
        UpdateCorsPolicyRequest {
            allow_all_origins: allow_all,
            allowed_origins: origins.iter().map(|value| (*value).to_owned()).collect(),
            allow_credentials: credentials,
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
        assert_eq!(normalize_environment("  "), "production");
        assert_eq!(normalize_environment(" DEV "), "dev");
    }
}
