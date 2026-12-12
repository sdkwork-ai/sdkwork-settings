-- sdkwork:migration
-- id: 0004_enterprise_admin_preference
-- engine: postgres
-- module: sdkwork-settings
-- purpose: Repair databases whose consolidated baseline was applied before the
--   enterprise admin preference table was folded into it. The table was added
--   to ddl/baseline/postgres/0001_settings_baseline.sql (152d49e) with no
--   incremental migration, and the baseline strategy records every shipped
--   migration as applied when the baseline is applied, so those databases
--   never executed a statement creating stg_enterprise_admin_preference and
--   every preferences.retrieve / preferences.update call failed with
--   relation "stg_enterprise_admin_preference" does not exist. This migration
--   is idempotent: it creates the table exactly as the baseline defines it
--   when absent and is a no-op on a correctly provisioned database.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s
-- contract_version: 1.0.0

-- 企业后台组织偏好表(非秘密配置,按租户与组织隔离)
CREATE TABLE IF NOT EXISTS stg_enterprise_admin_preference (
    id BIGINT NOT NULL,
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    preference_values JSONB NOT NULL,
    version BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT (NOW() AT TIME ZONE 'UTC'),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT (NOW() AT TIME ZONE 'UTC'),
    created_by BIGINT,
    updated_by BIGINT,
    CONSTRAINT pk_stg_enterprise_admin_preference PRIMARY KEY (id),
    CONSTRAINT uk_stg_enterprise_admin_preference_tenant_org UNIQUE (tenant_id, organization_id),
    CONSTRAINT ck_stg_enterprise_admin_preference_version CHECK (version >= 1)
);
