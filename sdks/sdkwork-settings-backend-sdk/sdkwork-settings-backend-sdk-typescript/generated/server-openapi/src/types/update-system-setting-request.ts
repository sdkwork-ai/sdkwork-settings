import type { ConfigScope } from './config-scope';
import type { ConfigValueType } from './config-value-type';

/** Request body for updating a single system setting. */
export interface UpdateSystemSettingRequest {
  /** New setting payload. */
  settingValue: Record<string, unknown>;
  valueType: ConfigValueType;
  scope: ConfigScope;
  /** Scope qualifier. Must be null when scope is 'global'. */
  scopeValue?: string | null;
}
