# Settings Database

SDKWork Settings 数据库契约与生命周期资产目录。

Authority: `../sdkwork-specs/DATABASE_SPEC.md`, `../sdkwork-specs/DATABASE_FRAMEWORK_SPEC.md`。

## Initialization state

This module is in **initialization state** for greenfield deployments:

1. **Baseline**: `database/ddl/baseline/{engine}/0001_settings_baseline.sql` contains the consolidated preference, tenant/system config, enterprise preference, and CORS policy DDL.
2. **Migrations**: `database/migrations/{engine}/` carries ordered incremental changes, including `0006_settings_retire_unwritten_config_revision.up.sql`, which retires the never-written revision table.
3. **Drift**: run `pnpm db:drift:check` before release.

## Commands

```bash
pnpm run db:validate
pnpm run db:materialize:contract
pnpm run db:plan
pnpm run db:init
pnpm run db:migrate
pnpm run db:seed
pnpm run db:status
pnpm run db:drift:check
```
