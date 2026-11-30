import type { PreferenceValueType } from './preference-value-type';

/** A single preference upsert in a bulk update request. */
export interface BulkUpdateUserPreferenceItem {
  namespace: string;
  preferenceKey: string;
  /** Preference payload; serialized JSON must not exceed 64 KiB. */
  value: Record<string, unknown>;
  valueType: PreferenceValueType;
}
