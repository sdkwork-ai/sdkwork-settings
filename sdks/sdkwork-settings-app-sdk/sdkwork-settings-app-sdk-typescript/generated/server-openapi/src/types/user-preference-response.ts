import type { SdkWorkResourceData } from './sdk-work-resource-data';
import type { UserPreference } from './user-preference';

/** Single user preference response envelope. */
export interface UserPreferenceResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item?: UserPreference; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
