import type { PlatformCorsPolicy } from './platform-cors-policy';

/** SdkWorkApiResponse envelope carrying the platform CORS policy as data.item. */
export interface PlatformCorsPolicyResponse {
  code: 0;
  /** Server-owned request correlation id. */
  traceId: string;
  data: { item: PlatformCorsPolicy; };
}
