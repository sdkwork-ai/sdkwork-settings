import type { EnterpriseAdminPreferenceValues } from './enterprise-admin-preference-values';

export interface EnterpriseAdminPreferences {
  id: 'current';
  values: EnterpriseAdminPreferenceValues;
  /** Monotonically increasing preference version encoded as an int64 string. */
  version: string;
  updatedAt: string;
  /** Deployment-managed proxy credential presence only; secret material is never returned. */
  proxyCredentialConfigured: boolean;
}
