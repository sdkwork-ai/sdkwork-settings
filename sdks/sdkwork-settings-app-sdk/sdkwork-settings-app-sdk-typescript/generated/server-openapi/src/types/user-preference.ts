import type { PreferenceValueType } from './preference-value-type';

/** A single user preference entry. */
export interface UserPreference {
  /** Unique preference identifier. */
  id: string;
  /** Owning tenant identifier. */
  tenantId: string;
  /** Owning user identifier. */
  userId: string;
  /** Preference namespace, for example 'ui' or 'editor'. */
  namespace: string;
  /** Preference key within the namespace. */
  preferenceKey: string;
  /** Preference payload. Shape is governed by valueType. */
  preferenceValue: Record<string, unknown>;
  valueType: PreferenceValueType;
  /** Creation timestamp (UTC). */
  createdAt: string;
  /** Last update timestamp (UTC). */
  updatedAt: string;
}
