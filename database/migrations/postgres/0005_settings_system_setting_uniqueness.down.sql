-- sdkwork:migration
-- id: 0005_settings_system_setting_uniqueness
-- engine: postgres
-- module: sdkwork-settings
-- purpose: Revert the (namespace, setting_key) unique index.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 30min

SET lock_timeout = '5s';
SET statement_timeout = '30min';

DROP INDEX CONCURRENTLY IF EXISTS uk_stg_system_setting_namespace_key;
