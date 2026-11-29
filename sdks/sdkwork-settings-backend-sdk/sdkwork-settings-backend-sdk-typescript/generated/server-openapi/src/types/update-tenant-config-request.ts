import type { ConfigValueType } from './config-value-type';

/** Request body for updating a single tenant configuration. */
export interface UpdateTenantConfigRequest {
  /** New configuration payload. */
  configValue: Record<string, unknown>;
  valueType: ConfigValueType;
}
