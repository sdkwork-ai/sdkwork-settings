/** The runtime CORS policy the platform edge enforces for a deployment. */
export interface PlatformCorsPolicy {
  /** When true the edge accepts every origin and allowedOrigins is ignored. */
  allowAllOrigins: boolean;
  /** Exact origins and host wildcards the edge accepts, unioned with the static configuration floor. */
  allowedOrigins: string[];
  /** Request methods the preflight accepts, unioned with the deployment floor. */
  allowedMethods?: ('GET' | 'HEAD' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'OPTIONS')[];
  /** Request headers the preflight accepts, unioned with the deployment floor. */
  allowedHeaders?: string[];
  /** Response headers exposed to the browser, unioned with the deployment floor. */
  exposeHeaders?: string[];
  /** Preflight cache window (Access-Control-Max-Age); null keeps the edge default. */
  maxAgeSeconds?: number | null;
  /** Whether a preflight may opt into Private Network Access. */
  allowPrivateNetwork?: boolean;
  /** Whether credential-bearing cross-origin requests are allowed. */
  allowCredentials: boolean;
  /** Monotonic policy version; 0 means no row is stored for the scope. */
  version: string;
  /** When the stored policy last changed. */
  updatedAt: string;
}
