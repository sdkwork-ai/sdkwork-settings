import type { SdkWorkPageData } from './sdk-work-page-data';
import type { TenantConfig } from './tenant-config';

/** Tenant configuration list response envelope. */
export interface TenantConfigListResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & SdkWorkPageData & { items?: TenantConfig[]; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
