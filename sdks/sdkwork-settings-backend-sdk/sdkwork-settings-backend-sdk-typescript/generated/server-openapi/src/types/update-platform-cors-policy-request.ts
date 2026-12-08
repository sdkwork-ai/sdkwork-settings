/** Replacement platform CORS policy. Omitted fields fall back to the handler defaults. */
export interface UpdatePlatformCorsPolicyRequest {
  /** When true the edge accepts every origin; allowedOrigins must then be empty. */
  allowAllOrigins?: boolean;
  allowedOrigins?: string[];
  allowedMethods?: ('GET' | 'HEAD' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'OPTIONS')[];
  allowedHeaders?: string[];
  exposeHeaders?: string[];
  maxAgeSeconds?: number | null;
  allowPrivateNetwork?: boolean;
  /** Optimistic-concurrency guard: the version the operator edited. A stale value is rejected with 409. */
  expectedVersion?: string;
  allowCredentials?: boolean;
}
