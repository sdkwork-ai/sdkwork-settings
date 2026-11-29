import { backendApiPath } from './paths';
import type { ApiRequestOptions, HttpClient } from '../http/client';

import type { EnterpriseAdminPreferences, EnterpriseAdminPreferencesUpdate } from '../types';


export class EnterpriseAdminPreferencesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve enterprise admin preferences */
  async retrieve(requestOptions?: ApiRequestOptions): Promise<EnterpriseAdminPreferences> {
    return this.client.request<EnterpriseAdminPreferences>(backendApiPath(`/settings/enterprise_admin/preferences`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Partially update enterprise admin preferences */
  async update(body: EnterpriseAdminPreferencesUpdate, requestOptions?: ApiRequestOptions): Promise<EnterpriseAdminPreferences> {
    return this.client.request<EnterpriseAdminPreferences>(backendApiPath(`/settings/enterprise_admin/preferences`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class EnterpriseAdminApi {
  public readonly preferences: EnterpriseAdminPreferencesApi;

  constructor(client: HttpClient) {
    this.preferences = new EnterpriseAdminPreferencesApi(client);
  }

}

export function createEnterpriseAdminApi(client: HttpClient): EnterpriseAdminApi {
  return new EnterpriseAdminApi(client);
}
