import type { ConfigScope } from './config-scope';
import type { ConfigValueType } from './config-value-type';

/** A single system setting entry. */
export interface SystemSetting {
  /** Unique system setting identifier. */
  id: string;
  /** Setting namespace. */
  namespace: string;
  /** Setting key within the namespace. */
  settingKey: string;
  /** Setting payload. Shape is governed by valueType. */
  settingValue: Record<string, unknown>;
  valueType: ConfigValueType;
  scope: ConfigScope;
  /** Scope qualifier, for example a region code when scope is 'region'. Null when scope is 'global'. */
  scopeValue: string | null;
  /** Creation timestamp (UTC). */
  createdAt: string;
  /** Last update timestamp (UTC). */
  updatedAt: string;
  /** Identifier of the operator who created the setting. */
  createdBy: string;
  /** Identifier of the operator who last updated the setting. */
  updatedBy: string;
}
