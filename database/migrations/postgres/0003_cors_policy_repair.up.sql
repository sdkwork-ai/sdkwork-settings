-- sdkwork:migration
-- id: 0003_cors_policy_repair
-- engine: postgres
-- module: sdkwork-settings
-- purpose: Repair databases whose consolidated baseline was applied before the
--   CORS policy table was folded into it. The baseline strategy records every
--   shipped migration as applied when the baseline is applied, so those
--   databases never executed 0001/0002 and have no stg_cors_policy row. This
--   migration is idempotent: it creates the table when absent, adds the option
--   columns to a 0001-shaped table, and adds any missing constraint, so it is a
--   no-op on a correctly provisioned database.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s
-- contract_version: 1.0.0

CREATE TABLE IF NOT EXISTS stg_cors_policy (
    id BIGINT NOT NULL,
    tenant_id TEXT NOT NULL,
    environment TEXT NOT NULL,
    allow_all_origins BOOLEAN NOT NULL DEFAULT FALSE,
    allowed_origins JSONB NOT NULL DEFAULT '[]'::jsonb,
    allowed_methods JSONB NOT NULL DEFAULT '[]'::jsonb,
    allowed_headers JSONB NOT NULL DEFAULT '[]'::jsonb,
    expose_headers JSONB NOT NULL DEFAULT '[]'::jsonb,
    max_age_seconds INTEGER,
    allow_private_network BOOLEAN NOT NULL DEFAULT FALSE,
    allow_credentials BOOLEAN NOT NULL DEFAULT TRUE,
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT (NOW() AT TIME ZONE 'UTC'),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT (NOW() AT TIME ZONE 'UTC'),
    created_by BIGINT,
    updated_by BIGINT
);

ALTER TABLE stg_cors_policy
    ADD COLUMN IF NOT EXISTS allowed_methods JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS allowed_headers JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS expose_headers JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS max_age_seconds INTEGER,
    ADD COLUMN IF NOT EXISTS allow_private_network BOOLEAN NOT NULL DEFAULT FALSE;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'pk_stg_cors_policy'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy ADD CONSTRAINT pk_stg_cors_policy PRIMARY KEY (id);
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'uk_stg_cors_policy_tenant_env'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy
            ADD CONSTRAINT uk_stg_cors_policy_tenant_env UNIQUE (tenant_id, environment);
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_stg_cors_policy_version'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy
            ADD CONSTRAINT ck_stg_cors_policy_version CHECK (version >= 1);
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_stg_cors_policy_origins_type'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy
            ADD CONSTRAINT ck_stg_cors_policy_origins_type
            CHECK (jsonb_typeof(allowed_origins) = 'array');
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_stg_cors_policy_methods_type'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy
            ADD CONSTRAINT ck_stg_cors_policy_methods_type
            CHECK (jsonb_typeof(allowed_methods) = 'array');
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_stg_cors_policy_headers_type'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy
            ADD CONSTRAINT ck_stg_cors_policy_headers_type
            CHECK (jsonb_typeof(allowed_headers) = 'array');
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_stg_cors_policy_expose_type'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy
            ADD CONSTRAINT ck_stg_cors_policy_expose_type
            CHECK (jsonb_typeof(expose_headers) = 'array');
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_stg_cors_policy_max_age'
          AND conrelid = 'stg_cors_policy'::regclass
    ) THEN
        ALTER TABLE stg_cors_policy
            ADD CONSTRAINT ck_stg_cors_policy_max_age
            CHECK (max_age_seconds IS NULL OR (max_age_seconds >= 0 AND max_age_seconds <= 86400));
    END IF;
END
$$;

CREATE INDEX IF NOT EXISTS idx_stg_cors_policy_tenant
    ON stg_cors_policy (tenant_id);

CREATE INDEX IF NOT EXISTS idx_stg_cors_policy_environment
    ON stg_cors_policy (environment);
