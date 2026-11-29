import type { SdkWorkResourceData } from './sdk-work-resource-data';
import type { SystemSetting } from './system-setting';

/** Single system setting response envelope. */
export interface SystemSettingResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item?: SystemSetting; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
