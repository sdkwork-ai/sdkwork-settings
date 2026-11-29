import type { FieldError } from './field-error';

/** RFC 9457 problem detail for HTTP 4xx/5xx responses. See API_SPEC.md §15.2. */
export interface ProblemDetail {
  type: string;
  title: string;
  status: number;
  /** Numeric error result code. MUST be non-zero. See API_SPEC.md §15.3. */
  code: number;
  detail?: string;
  /** Request endpoint occurrence in the form {METHOD} {routeTemplate}. */
  instance?: string;
  /** OpenAPI operation id for the failing request when resolved by the web framework. */
  operationId?: string;
  /** Server-owned request correlation id. Same semantics as SdkWorkApiResponse.traceId. */
  traceId: string;
  errors?: FieldError[];
}
