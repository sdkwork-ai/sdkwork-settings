import type { SdkWorkPageData } from './sdk-work-page-data';
import type { SystemSetting } from './system-setting';

/** System settings list response envelope. */
export interface SystemSettingListResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkPageData & { items?: SystemSetting[]; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
