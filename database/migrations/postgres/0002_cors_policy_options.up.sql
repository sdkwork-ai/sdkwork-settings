-- sdkwork:migration
-- id: 0002_cors_policy_options
-- engine: postgres
-- module: sdkwork-settings
-- purpose: Complete the admin-managed CORS policy document with the method,
--   request-header, exposed-header, preflight max-age and Private Network
--   Access controls, so the config-file floor and the database store express
--   the same full CORS contract (CORS_SPEC.md §2, WEB_FRAMEWORK_SPEC.md §12).
--   Empty arrays mean "no operator addition"; readers union them onto the
--   deployment floor.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s
-- contract_version: 1.0.0

-- 0002: complete the admin-managed CORS policy document.
--
-- The operator-facing policy must express the full CORS response contract
-- (CORS_SPEC §2 layer 3, WEB_FRAMEWORK_SPEC §12): origins and flags (0001) plus
-- the method, request-header, exposed-header, preflight max-age and Private
-- Network Access controls. Empty arrays mean "no operator addition" — the edge
-- merges them onto its static floor rather than replacing it.
ALTER TABLE stg_cors_policy
    ADD COLUMN IF NOT EXISTS allowed_methods JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS allowed_headers JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS expose_headers JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS max_age_seconds INTEGER,
    ADD COLUMN IF NOT EXISTS allow_private_network BOOLEAN NOT NULL DEFAULT FALSE;

ALTER TABLE stg_cors_policy
    ADD CONSTRAINT ck_stg_cors_policy_max_age
        CHECK (max_age_seconds IS NULL OR (max_age_seconds >= 0 AND max_age_seconds <= 86400)),
    ADD CONSTRAINT ck_stg_cors_policy_methods_type
        CHECK (jsonb_typeof(allowed_methods) = 'array'),
    ADD CONSTRAINT ck_stg_cors_policy_headers_type
        CHECK (jsonb_typeof(allowed_headers) = 'array'),
    ADD CONSTRAINT ck_stg_cors_policy_expose_type
        CHECK (jsonb_typeof(expose_headers) = 'array');
