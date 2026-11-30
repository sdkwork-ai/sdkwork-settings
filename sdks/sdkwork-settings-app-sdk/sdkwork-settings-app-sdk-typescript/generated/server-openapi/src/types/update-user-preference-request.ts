import type { PreferenceValueType } from './preference-value-type';

/** Request body for updating a single user preference. */
export interface UpdateUserPreferenceRequest {
  /** New preference payload. */
  value: Record<string, unknown>;
  valueType: PreferenceValueType;
}
