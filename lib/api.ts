import Constants from 'expo-constants';
import { Platform } from 'react-native';

import { tokenStore } from './token-store';

const isWeb = Platform.OS === 'web';
const TIMEOUT_MS = 150_000;

type Method = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export class ApiError extends Error {
  readonly status: number;

  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }

  get isOffline() {
    return this.status === 0;
  }

  get isSignedOut() {
    return this.status === 401;
  }
}

function serverUrl() {
  if (process.env.EXPO_PUBLIC_API_URL) return process.env.EXPO_PUBLIC_API_URL;
  if (isWeb) return __DEV__ ? 'http://localhost:8080' : '';
  return Constants.expoConfig?.extra?.serverUrl ?? '';
}

class ApiClient {
  private readonly baseUrl: string;

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl;
  }

  get<T>(path: string) {
    return this.request<T>('GET', path);
  }

  post<T>(path: string, body?: unknown) {
    return this.request<T>('POST', path, body);
  }

  put<T>(path: string, body: unknown) {
    return this.request<T>('PUT', path, body);
  }

  patch<T>(path: string, body: unknown) {
    return this.request<T>('PATCH', path, body);
  }

  delete<T>(path: string, body?: unknown) {
    return this.request<T>('DELETE', path, body);
  }

  private async headers(hasBody: boolean) {
    const headers: Record<string, string> = {};
    if (hasBody) headers['Content-Type'] = 'application/json';
    if (!isWeb) headers['X-Client'] = 'native';
    const token = await tokenStore.read();
    if (token) headers.Authorization = `Bearer ${token}`;
    return headers;
  }

  private async request<T>(method: Method, path: string, body?: unknown): Promise<T> {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), TIMEOUT_MS);
    try {
      const response = await fetch(`${this.baseUrl}/api${path}`, {
        method,
        headers: await this.headers(body !== undefined),
        body: body === undefined ? undefined : JSON.stringify(body),
        credentials: isWeb ? 'include' : 'omit',
        signal: controller.signal,
      });
      const data = await response.json().catch(() => null);
      if (!response.ok) {
        throw new ApiError(
          data?.error ?? 'The server could not do that. Try again in a minute.',
          response.status,
        );
      }
      return data as T;
    } catch (error) {
      if (error instanceof ApiError) throw error;
      throw new ApiError('Could not reach the server. Check your internet and try again.', 0);
    } finally {
      clearTimeout(timer);
    }
  }
}

export const api = new ApiClient(serverUrl());
