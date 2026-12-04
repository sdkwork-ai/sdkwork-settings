/** The runtime CORS policy the platform edge enforces for a deployment. */
export interface PlatformCorsPolicy {
  /** When true the edge accepts every origin and allowedOrigins is ignored. */
  allowAllOrigins: boolean;
  /** Exact origins and host wildcards the edge accepts, unioned with the static configuration floor. */
  allowedOrigins: string[];
  /** Whether credential-bearing cross-origin requests are allowed. */
  allowCredentials: boolean;
  /** Monotonic policy version; 0 means no row is stored for the scope. */
  version: string;
  /** When the stored policy last changed. */
  updatedAt: string;
}
