/** Replacement platform CORS policy. Omitted fields fall back to the handler defaults. */
export interface UpdatePlatformCorsPolicyRequest {
  /** When true the edge accepts every origin; allowedOrigins must then be empty. */
  allowAllOrigins?: boolean;
  allowedOrigins?: string[];
  allowCredentials?: boolean;
}
