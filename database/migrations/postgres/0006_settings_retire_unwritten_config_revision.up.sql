-- sdkwork:migration
-- id: 0006_settings_retire_unwritten_config_revision
-- engine: postgres
-- module: settings
-- purpose: Retire stg_config_revision. Configuration writes never populated this
--   table, and the revisions endpoint currently returns an empty placeholder
--   page; removing the unused schema object avoids a permanently empty table
--   masquerading as an audit history.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS stg_config_revision;

COMMIT;
