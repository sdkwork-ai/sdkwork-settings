ALTER TABLE stg_cors_policy
    DROP CONSTRAINT IF EXISTS ck_stg_cors_policy_max_age,
    DROP CONSTRAINT IF EXISTS ck_stg_cors_policy_methods_type,
    DROP CONSTRAINT IF EXISTS ck_stg_cors_policy_headers_type,
    DROP CONSTRAINT IF EXISTS ck_stg_cors_policy_expose_type;

ALTER TABLE stg_cors_policy
    DROP COLUMN IF EXISTS allowed_methods,
    DROP COLUMN IF EXISTS allowed_headers,
    DROP COLUMN IF EXISTS expose_headers,
    DROP COLUMN IF EXISTS max_age_seconds,
    DROP COLUMN IF EXISTS allow_private_network;
