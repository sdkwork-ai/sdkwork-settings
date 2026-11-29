import type { EnterpriseAdminPreferences } from './enterprise-admin-preferences';

export interface EnterpriseAdminPreferencesResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx. */
  code: 0;
  data: unknown & { item: EnterpriseAdminPreferences; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
