import type { BulkUpdateUserPreferenceItemResult } from './bulk-update-user-preference-item-result';

export interface BulkUpdateUserPreferenceResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & { items: BulkUpdateUserPreferenceItemResult[]; allOrNothing: true; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
