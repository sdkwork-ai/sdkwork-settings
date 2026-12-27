-- sdkwork:migration
-- id: 0005_settings_system_setting_uniqueness
-- engine: postgres
-- module: sdkwork-settings
-- purpose: Add the effective (namespace, setting_key) unique index that the
--   system-setting upsert uses on conflict. The legacy four-column unique
--   constraint (namespace, setting_key, scope, scope_value) does not block
--   duplicate rows when nullable scope_value is NULL.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent build; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 30min
--
-- Run outside a transaction (CREATE INDEX CONCURRENTLY is rejected inside one).
-- If existing duplicate (namespace, setting_key) rows exist, the unique build
-- fails closed; reconcile the duplicate rows explicitly and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '30min';

CREATE UNIQUE INDEX CONCURRENTLY IF NOT EXISTS uk_stg_system_setting_namespace_key
    ON stg_system_setting (namespace, setting_key);
