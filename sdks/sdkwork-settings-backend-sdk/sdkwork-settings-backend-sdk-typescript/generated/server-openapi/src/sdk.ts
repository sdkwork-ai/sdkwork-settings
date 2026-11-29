import { HttpClient, createHttpClient } from './http/client';
import type { SdkworkBackendConfig } from './types/common';
import type { AuthTokenManager } from '@sdkwork/sdk-common';

import { EnterpriseAdminApi, createEnterpriseAdminApi } from './api/enterprise-admin';
import { SettingsApi, createSettingsApi } from './api/settings';

export class SdkworkBackendClient {
  private httpClient: HttpClient;

  public readonly enterpriseAdmin: EnterpriseAdminApi;
  public readonly settings: SettingsApi;

  constructor(config: SdkworkBackendConfig) {
    this.httpClient = createHttpClient(config);
    this.enterpriseAdmin = createEnterpriseAdminApi(this.httpClient);

    this.settings = createSettingsApi(this.httpClient);
  }
  setAuthToken(token: string): this {
    this.httpClient.setAuthToken(token);
    return this;
  }

  setAccessToken(token: string): this {
    this.httpClient.setAccessToken(token);
    return this;
  }

  setTokenManager(manager: AuthTokenManager): this {
    this.httpClient.setTokenManager(manager);
    return this;
  }

  get http(): HttpClient {
    return this.httpClient;
  }
}

export function createClient(config: SdkworkBackendConfig): SdkworkBackendClient {
  return new SdkworkBackendClient(config);
}

export default SdkworkBackendClient;
