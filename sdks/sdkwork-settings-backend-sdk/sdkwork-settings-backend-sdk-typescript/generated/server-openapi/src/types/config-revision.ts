import type { ConfigOperation } from './config-operation';
import type { ConfigType } from './config-type';

/** A single configuration change revision record for audit. */
export interface ConfigRevision {
  /** Unique revision identifier. */
  id: string;
  /** Tenant context for the revision. */
  tenantId: string;
  configType: ConfigType;
  /** Identifier of the affected configuration resource. */
  configId: string;
  /** Configuration namespace affected by the change. */
  namespace: string;
  /** Configuration key affected by the change. */
  configKey: string;
  /** Previous configuration value. Null on create. */
  oldValue: Record<string, unknown>;
  /** New configuration value. Null on delete. */
  newValue: Record<string, unknown>;
  operation: ConfigOperation;
  /** Identifier of the operator who performed the change. */
  operatorId: string;
  /** Source IP address of the operator. */
  operatorIp: string;
  /** Revision timestamp (UTC). */
  createdAt: string;
}
