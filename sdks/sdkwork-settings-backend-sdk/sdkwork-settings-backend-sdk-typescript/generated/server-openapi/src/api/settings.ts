import { backendApiPath } from './paths';
import type { ApiRequestOptions, HttpClient } from '../http/client';

import type { ConfigRevision, PlatformCorsPolicy, SdkWorkPageData, SystemSetting, TenantConfig, UpdatePlatformCorsPolicyRequest, UpdateSystemSettingRequest, UpdateTenantConfigRequest } from '../types';


export interface SettingsSystemCorsSettingsRetrieveParams {
  environment?: string;
}

export interface SettingsSystemCorsSettingsUpdateParams {
  environment?: string;
}

export class SettingsSystemCorsSettingsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve the platform CORS policy */
  async retrieve(params?: SettingsSystemCorsSettingsRetrieveParams, requestOptions?: ApiRequestOptions): Promise<PlatformCorsPolicy> {
    const query = buildQueryString([
      { name: 'environment', value: params?.environment, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<PlatformCorsPolicy>(appendQueryString(backendApiPath(`/settings/system/cors/settings`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Replace the platform CORS policy */
  async update(body: UpdatePlatformCorsPolicyRequest, params?: SettingsSystemCorsSettingsUpdateParams, requestOptions?: ApiRequestOptions): Promise<PlatformCorsPolicy> {
    const query = buildQueryString([
      { name: 'environment', value: params?.environment, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<PlatformCorsPolicy>(appendQueryString(backendApiPath(`/settings/system/cors/settings`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class SettingsSystemCorsApi {
  public readonly settings: SettingsSystemCorsSettingsApi;

  constructor(client: HttpClient) {
    this.settings = new SettingsSystemCorsSettingsApi(client);
  }

}

export class SettingsSystemApi {
  public readonly cors: SettingsSystemCorsApi;

  constructor(client: HttpClient) {
    this.cors = new SettingsSystemCorsApi(client);
  }

}

export interface SettingsRevisionsListParams {
  configType?: 'user' | 'tenant' | 'system';
  namespace_?: string;
  configId?: string;
  page?: number;
  pageSize?: number;
}

export class SettingsRevisionsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List configuration revision history */
  async list(params?: SettingsRevisionsListParams, requestOptions?: ApiRequestOptions): Promise<SdkWorkPageData & { items?: ConfigRevision[]; }> {
    const query = buildQueryString([
      { name: 'config_type', value: params?.configType, style: 'form', explode: true, allowReserved: false },
      { name: 'namespace', value: params?.namespace_, style: 'form', explode: true, allowReserved: false },
      { name: 'config_id', value: params?.configId, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<SdkWorkPageData & { items?: ConfigRevision[]; }>(appendQueryString(backendApiPath(`/settings/revisions`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export interface SettingsSystemSettingsListParams {
  namespace_?: string;
  scope?: 'global' | 'region';
  page?: number;
  pageSize?: number;
}

export class SettingsSystemSettingsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List system settings */
  async list(params?: SettingsSystemSettingsListParams, requestOptions?: ApiRequestOptions): Promise<SdkWorkPageData & { items?: SystemSetting[]; }> {
    const query = buildQueryString([
      { name: 'namespace', value: params?.namespace_, style: 'form', explode: true, allowReserved: false },
      { name: 'scope', value: params?.scope, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<SdkWorkPageData & { items?: SystemSetting[]; }>(appendQueryString(backendApiPath(`/settings/system_settings`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Retrieve a single system setting */
  async retrieve(namespace_: string, key: string, requestOptions?: ApiRequestOptions): Promise<SystemSetting> {
    return this.client.request<SystemSetting>(backendApiPath(`/settings/system_settings/${serializePathParameter(namespace_, { name: 'namespace', style: 'simple', explode: false })}/${serializePathParameter(key, { name: 'key', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update a system setting */
  async update(namespace_: string, key: string, body: UpdateSystemSettingRequest, requestOptions?: ApiRequestOptions): Promise<SystemSetting> {
    return this.client.request<SystemSetting>(backendApiPath(`/settings/system_settings/${serializePathParameter(namespace_, { name: 'namespace', style: 'simple', explode: false })}/${serializePathParameter(key, { name: 'key', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface SettingsTenantConfigsListParams {
  namespace_?: string;
  page?: number;
  pageSize?: number;
}

export class SettingsTenantConfigsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List tenant configurations */
  async list(params?: SettingsTenantConfigsListParams, requestOptions?: ApiRequestOptions): Promise<SdkWorkPageData & { items?: TenantConfig[]; }> {
    const query = buildQueryString([
      { name: 'namespace', value: params?.namespace_, style: 'form', explode: true, allowReserved: false },
      { name: 'page', value: params?.page, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<SdkWorkPageData & { items?: TenantConfig[]; }>(appendQueryString(backendApiPath(`/settings/tenant_configs`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Retrieve a single tenant configuration */
  async retrieve(namespace_: string, key: string, requestOptions?: ApiRequestOptions): Promise<TenantConfig> {
    return this.client.request<TenantConfig>(backendApiPath(`/settings/tenant_configs/${serializePathParameter(namespace_, { name: 'namespace', style: 'simple', explode: false })}/${serializePathParameter(key, { name: 'key', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update a tenant configuration */
  async update(namespace_: string, key: string, body: UpdateTenantConfigRequest, requestOptions?: ApiRequestOptions): Promise<TenantConfig> {
    return this.client.request<TenantConfig>(backendApiPath(`/settings/tenant_configs/${serializePathParameter(namespace_, { name: 'namespace', style: 'simple', explode: false })}/${serializePathParameter(key, { name: 'key', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class SettingsApi {
  public readonly tenantConfigs: SettingsTenantConfigsApi;
  public readonly systemSettings: SettingsSystemSettingsApi;
  public readonly revisions: SettingsRevisionsApi;
  public readonly system: SettingsSystemApi;

  constructor(client: HttpClient) {
    this.tenantConfigs = new SettingsTenantConfigsApi(client);
    this.systemSettings = new SettingsSystemSettingsApi(client);
    this.revisions = new SettingsRevisionsApi(client);
    this.system = new SettingsSystemApi(client);
  }

}

export function createSettingsApi(client: HttpClient): SettingsApi {
  return new SettingsApi(client);
}

function appendQueryString(path: string, rawQueryString: string): string {
  const query = rawQueryString.replace(/^\?+/, '');
  if (!query) {
    return path;
  }
  return path.includes('?') ? `${path}&${query}` : `${path}?${query}`;
}

interface PathParameterSpec {
  name: string;
  style: string;
  explode: boolean;
}

function serializePathParameter(value: unknown, spec: PathParameterSpec): string {
  if (value === undefined || value === null) {
    return '';
  }

  const style = spec.style || 'simple';
  if (Array.isArray(value)) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (typeof value === 'object') {
    return serializePathObject(spec.name, value as Record<string, unknown>, style, spec.explode);
  }
  return pathPrefix(spec.name, style, false) + encodePathValue(serializePathPrimitive(value));
}

function serializePathArray(name: string, values: unknown[], style: string, explode: boolean): string {
  const serialized = values
    .filter((item) => item !== undefined && item !== null)
    .map((item) => encodePathValue(serializePathPrimitive(item)));
  if (serialized.length === 0) {
    return pathPrefix(name, style, false);
  }
  if (style === 'matrix') {
    return explode
      ? serialized.map((item) => `;${name}=${item}`).join('')
      : `;${name}=${serialized.join(',')}`;
  }
  return pathPrefix(name, style, false) + serialized.join(explode ? '.' : ',');
}

function serializePathObject(name: string, value: Record<string, unknown>, style: string, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return pathPrefix(name, style, true);
  }
  if (style === 'matrix') {
    return explode
      ? entries.map(([key, entryValue]) => `;${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join('')
      : `;${name}=${entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',')}`;
  }
  const serialized = explode
    ? entries.map(([key, entryValue]) => `${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join(style === 'label' ? '.' : ',')
    : entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',');
  return pathPrefix(name, style, true) + serialized;
}

function pathPrefix(name: string, style: string, _objectValue: boolean): string {
  if (style === 'label') return '.';
  if (style === 'matrix') return `;${name}`;
  return '';
}

function encodePathValue(value: string): string {
  return encodeURIComponent(value);
}

function serializePathPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}
interface QueryParameterSpec {
  name: string;
  value: unknown;
  style: string;
  explode: boolean;
  allowReserved: boolean;
  contentType?: string;
}

function buildQueryString(parameters: QueryParameterSpec[]): string {
  const pairs: string[] = [];
  for (const parameter of parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

function appendSerializedParameter(pairs: string[], parameter: QueryParameterSpec): void {
  if (parameter.value === undefined || parameter.value === null) {
    return;
  }

  if (parameter.contentType) {
    pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(JSON.stringify(parameter.value), parameter.allowReserved)}`);
    return;
  }

  const style = parameter.style || 'form';
  if (style === 'deepObject') {
    appendDeepObjectParameter(pairs, parameter.name, parameter.value, parameter.allowReserved);
    return;
  }

  if (Array.isArray(parameter.value)) {
    appendArrayParameter(pairs, parameter.name, parameter.value, style, parameter.explode, parameter.allowReserved);
    return;
  }

  if (typeof parameter.value === 'object') {
    appendObjectParameter(pairs, parameter.name, parameter.value as Record<string, unknown>, style, parameter.explode, parameter.allowReserved);
    return;
  }

  pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(serializePrimitive(parameter.value), parameter.allowReserved)}`);
}

function appendArrayParameter(
  pairs: string[],
  name: string,
  value: unknown[],
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const values = value
    .filter((item) => item !== undefined && item !== null)
    .map((item) => serializePrimitive(item));
  if (values.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const item of values) {
      pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(item, allowReserved)}`);
    }
    return;
  }

  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(values.join(','), allowReserved)}`);
}

function appendObjectParameter(
  pairs: string[],
  name: string,
  value: Record<string, unknown>,
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const [key, entryValue] of entries) {
      pairs.push(`${encodeQueryComponent(key)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
    }
    return;
  }

  const serialized = entries.flatMap(([key, entryValue]) => [key, serializePrimitive(entryValue)]).join(',');
  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serialized, allowReserved)}`);
}

function appendDeepObjectParameter(
  pairs: string[],
  name: string,
  value: unknown,
  allowReserved: boolean,
): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serializePrimitive(value), allowReserved)}`);
    return;
  }

  for (const [key, entryValue] of Object.entries(value as Record<string, unknown>)) {
    if (entryValue === undefined || entryValue === null) {
      continue;
    }
    pairs.push(`${encodeQueryComponent(`${name}[${key}]`)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
  }
}

function serializePrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

function encodeQueryComponent(value: string): string {
  return encodeURIComponent(value);
}

function encodeQueryValue(value: string, allowReserved: boolean): string {
  const encoded = encodeURIComponent(value);
  if (!allowReserved) {
    return encoded;
  }
  return encoded.replace(/%3A/gi, ':')
    .replace(/%2F/gi, '/')
    .replace(/%3F/gi, '?')
    .replace(/%23/gi, '#')
    .replace(/%5B/gi, '[')
    .replace(/%5D/gi, ']')
    .replace(/%40/gi, '@')
    .replace(/%21/gi, '!')
    .replace(/%24/gi, '$')
    .replace(/%26/gi, '&')
    .replace(/%27/gi, "'")
    .replace(/%28/gi, '(')
    .replace(/%29/gi, ')')
    .replace(/%2A/gi, '*')
    .replace(/%2B/gi, '+')
    .replace(/%2C/gi, ',')
    .replace(/%3B/gi, ';')
    .replace(/%3D/gi, '=');
}
