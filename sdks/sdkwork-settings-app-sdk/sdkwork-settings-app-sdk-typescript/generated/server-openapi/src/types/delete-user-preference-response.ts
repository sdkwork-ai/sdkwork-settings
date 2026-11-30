import type { SdkWorkCommandData } from './sdk-work-command-data';

/** Delete user preference command response envelope. */
export interface DeleteUserPreferenceResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkCommandData;
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
