import type { ConfigRevision } from './config-revision';
import type { SdkWorkPageData } from './sdk-work-page-data';

/** Configuration revision list response envelope. */
export interface ConfigRevisionListResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkPageData & { items?: ConfigRevision[]; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
