import type { BulkUpdateUserPreferenceItem } from './bulk-update-user-preference-item';

/** Atomic bulk upsert request for the authenticated user's preferences. */
export interface BulkUpdateUserPreferenceRequest {
  items: BulkUpdateUserPreferenceItem[];
}
