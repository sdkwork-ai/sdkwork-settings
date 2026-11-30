# Changelog — SDKWork Settings App API

Contract changelog for `sdkwork-settings-app-api`. Follows the SDKWork API changelog standard from `sdkwork-specs/API_SPEC.md` (breaking, additive, deprecated, removed).

## 0.1.0

### Added
- Initial app-api contract for SDKWork Settings user preference management.
- Paths:
  - `GET /app/v3/api/settings/preferences` — list current user preferences (`preferences.list`).
  - `GET /app/v3/api/settings/preferences/{namespace}` — list preferences in a namespace (`preferences.entries.list`).
  - `GET /app/v3/api/settings/preferences/{namespace}/{key}` — retrieve a single preference (`preferences.entries.retrieve`).
  - `PUT /app/v3/api/settings/preferences/{namespace}/{key}` — update a single preference (`preferences.entries.update`).
  - `DELETE /app/v3/api/settings/preferences/{namespace}/{key}` — delete a preference, restoring default (`preferences.entries.delete`).
  - `POST /app/v3/api/settings/preferences/bulk_update` — atomic bulk upsert of 1–100 user preferences (`preferences.bulkUpdate`).
- Schemas: `UserPreference`, `UpdateUserPreferenceRequest`, `BulkUpdateUserPreferenceRequest`, `BulkUpdateUserPreferenceItem`, `BulkUpdateUserPreferenceResponse`, `PreferenceValueType`.
- `SdkWorkApiResponse` envelope (`code`/`data`/`traceId`) on success and `ProblemDetail` (`application/problem+json`) on error, per `sdkwork-specs/API_SPEC.md` §15.
- Data payload shapes: `data.item` (single resource), `data.items` + `data.pageInfo` (list), typed bulk `data.items` + `data.allOrNothing`.
- Dual-token authentication through `AuthToken` (HTTP bearer) and `AccessToken` (`Access-Token` header).
- Per-operation extensions `x-sdkwork-request-context: WebRequestContext` and `x-sdkwork-api-surface: app-api`.
- Error codes: 40001 (400), 40101 (401), 40301 (403), 40401 (404), 40901 (409), 50001 (500).
