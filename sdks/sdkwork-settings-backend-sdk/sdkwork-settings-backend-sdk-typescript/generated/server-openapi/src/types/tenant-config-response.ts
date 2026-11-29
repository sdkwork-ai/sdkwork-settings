import type { SdkWorkResourceData } from './sdk-work-resource-data';
import type { TenantConfig } from './tenant-config';

/** Single tenant configuration response envelope. */
export interface TenantConfigResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item?: TenantConfig; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
