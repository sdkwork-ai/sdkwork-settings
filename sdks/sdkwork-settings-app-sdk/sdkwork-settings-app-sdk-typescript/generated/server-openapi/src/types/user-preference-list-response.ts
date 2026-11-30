import type { SdkWorkPageData } from './sdk-work-page-data';
import type { UserPreference } from './user-preference';

/** User preference list response envelope. */
export interface UserPreferenceListResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkPageData & { items?: UserPreference[]; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
