import type { ConfigValueType } from './config-value-type';

/** A single tenant configuration entry. */
export interface TenantConfig {
  /** Unique tenant configuration identifier. */
  id: string;
  /** Owning tenant identifier. */
  tenantId: string;
  /** Configuration namespace. */
  namespace: string;
  /** Configuration key within the namespace. */
  configKey: string;
  /** Configuration payload. Shape is governed by valueType. */
  configValue: Record<string, unknown>;
  valueType: ConfigValueType;
  /** Creation timestamp (UTC). */
  createdAt: string;
  /** Last update timestamp (UTC). */
  updatedAt: string;
  /** Identifier of the operator who created the configuration. */
  createdBy: string;
  /** Identifier of the operator who last updated the configuration. */
  updatedBy: string;
}
