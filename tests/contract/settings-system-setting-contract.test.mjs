#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(
  path.join(ROOT, 'database/ddl/baseline/postgres/0001_settings_baseline.sql'),
  'utf8',
);
const up = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0005_settings_system_setting_uniqueness.up.sql'),
  'utf8',
);
const lib = readFileSync(
  path.join(ROOT, 'crates/sdkwork-settings-service-host/src/lib.rs'),
  'utf8',
);

assert.match(baseline, /CREATE UNIQUE INDEX IF NOT EXISTS uk_stg_system_setting_namespace_key\s+ON stg_system_setting \(namespace, setting_key\)/);
assert.match(up, /CREATE UNIQUE INDEX CONCURRENTLY IF NOT EXISTS uk_stg_system_setting_namespace_key/);
assert.match(lib, /ON CONFLICT \(namespace, setting_key\) DO UPDATE/);
assert.doesNotMatch(lib, /SELECT \*/);
assert.doesNotMatch(lib, /RETURNING \*/);

// The explicit projection must include every field the FromRow structs read.
for (const column of [
  'preference_value',
  'value_type',
  'created_by',
  'updated_by',
]) {
  assert.match(lib, new RegExp(`SELECT[^"]*${column}[^"]*FROM stg_user_preference`));
}
assert.match(lib, /SELECT id, namespace, setting_key, setting_value, value_type, scope, scope_value, created_at, updated_at, created_by, updated_by FROM stg_system_setting/);

process.stdout.write('settings-system-setting-contract.test.mjs passed\n');
