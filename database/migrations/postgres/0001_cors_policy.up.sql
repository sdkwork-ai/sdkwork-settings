-- sdkwork:migration
-- id: 0001_cors_policy
-- engine: postgres
-- module: sdkwork-settings
-- purpose: Create the platform runtime CORS policy row (CORS_SPEC.md layer 3)
--   that the admin console edits and every edge host reads through the
--   framework DynamicCorsPolicySource SPI. One row per (tenant, environment);
--   `version` is the change signal published through pg_notify.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s
-- contract_version: 1.0.0

-- Platform runtime CORS policy (CORS_SPEC.md layer 3).
--
-- Ownership: `sdkwork-settings` owns the stored policy. The edge hosts that
-- enforce it (the platform cloud gateway, the web server, any standalone
-- assembly host) read this row through the framework `DynamicCorsPolicySource`
-- SPI and never own a parallel copy.
--
-- One row per tenant/environment scope. `version` is the change signal the
-- edge's periodic scan compares against, so an operator save applies on every
-- process without a restart or redeploy.
CREATE TABLE IF NOT EXISTS stg_cors_policy (
    id BIGINT NOT NULL,
    tenant_id TEXT NOT NULL,
    environment TEXT NOT NULL,
    allow_all_origins BOOLEAN NOT NULL DEFAULT FALSE,
    allowed_origins JSONB NOT NULL DEFAULT '[]'::jsonb,
    allow_credentials BOOLEAN NOT NULL DEFAULT TRUE,
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT (NOW() AT TIME ZONE 'UTC'),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT (NOW() AT TIME ZONE 'UTC'),
    created_by BIGINT,
    updated_by BIGINT,
    CONSTRAINT pk_stg_cors_policy PRIMARY KEY (id),
    CONSTRAINT uk_stg_cors_policy_tenant_env UNIQUE (tenant_id, environment),
    CONSTRAINT ck_stg_cors_policy_version CHECK (version >= 1),
    CONSTRAINT ck_stg_cors_policy_origins_type
        CHECK (jsonb_typeof(allowed_origins) = 'array')
);

CREATE INDEX IF NOT EXISTS idx_stg_cors_policy_tenant
    ON stg_cors_policy (tenant_id);

CREATE INDEX IF NOT EXISTS idx_stg_cors_policy_environment
    ON stg_cors_policy (environment);
