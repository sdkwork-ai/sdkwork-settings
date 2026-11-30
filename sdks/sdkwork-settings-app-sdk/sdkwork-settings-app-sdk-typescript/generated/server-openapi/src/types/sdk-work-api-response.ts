/** Canonical SDKWork success response envelope. See API_SPEC.md §15.1. */
export interface SdkWorkApiResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  /** Operation-specific payload. Typed per operation through allOf or explicit schema refs. */
  data: unknown;
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
