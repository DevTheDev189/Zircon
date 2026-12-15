import { ref } from 'vue';
import type { UserProfile } from '../types';

const TOKEN_STORAGE_KEY = 'zircon.adminToken';

const jwtToken = ref<string>('');
const authenticated = ref<boolean>(false);
const sessionRestoring = ref<boolean>(true);
const currentUser = ref<UserProfile>({ username: 'admin', icon: 'emerald' });

export function getToken(): string {
  return jwtToken.value;
}

export async function api<T = unknown>(
  path: string,
  opts: RequestInit & { rawBody?: boolean } = {}
): Promise<T> {
  const headers: Record<string, string> = {
    ...(opts.headers as Record<string, string> | undefined),
  };
  if (jwtToken.value) {
    headers['Authorization'] = `Bearer ${jwtToken.value}`;
  }
  let body = opts.body;
  if (body && typeof body === 'object' && !(body instanceof FormData) && !opts.rawBody) {
    body = JSON.stringify(body);
    if (!headers['Content-Type']) headers['Content-Type'] = 'application/json';
  } else if (typeof body === 'string' && !headers['Content-Type']) {
    headers['Content-Type'] = 'application/json';
  }

  const res = await fetch(path, { ...opts, headers, body });
  if (res.status === 401) {
    await logout();
    throw new Error('Session expired. Please log in again.');
  }
  if (!res.ok) {
    const text = await res.text();
    throw new Error(text || `HTTP ${res.status}`);
  }
  if (res.status === 204) return {} as T;
  const contentType = res.headers.get('content-type') || '';
  if (contentType.includes('application/json')) {
    return (await res.json()) as T;
  }
  return (await res.text()) as unknown as T;
}

export async function login(username: string, password: string, totpCode?: string): Promise<void> {
  const res = await fetch('/api/auth/login', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username, password, totpCode: totpCode || undefined }),
  });
  if (!res.ok) {
    const msg = await res.text();
    throw new Error(msg || 'Invalid credentials');
  }
  const data = await res.json();
  jwtToken.value = data.token;
  currentUser.value = {
    username: data.username || username,
    icon: data.icon || 'emerald',
    totpEnabled: data.totpEnabled,
    role: data.role || 'owner',
    allowedInstances: data.allowedInstances ?? null,
    mustChangePassword: data.mustChangePassword,
  };
  try {
    localStorage.setItem(TOKEN_STORAGE_KEY, data.token);
  } catch {
    /* ignore */
  }
  await loadAuthMe();
  sessionRestoring.value = false;
  authenticated.value = true;
}

export async function loadAuthMe(): Promise<void> {
  try {
    const data = await api<UserProfile>('/api/auth/me');
    currentUser.value = {
      username: data.username,
      icon: data.icon,
      totpEnabled: data.totpEnabled,
      role: data.role || 'owner',
      allowedInstances: data.allowedInstances ?? null,
      mustChangePassword: data.mustChangePassword,
    };
  } catch {
    /* keep current */
  }
}

export async function restoreSession(): Promise<boolean> {
  let token: string | null = null;
  try {
    token = localStorage.getItem(TOKEN_STORAGE_KEY);
  } catch {
    /* ignore */
  }
  if (!token) {
    sessionRestoring.value = false;
    return false;
  }
  jwtToken.value = token;
  try {
    const data = await api<UserProfile>('/api/auth/me');
    currentUser.value = {
      username: data.username,
      icon: data.icon,
      totpEnabled: data.totpEnabled,
      role: data.role || 'owner',
      allowedInstances: data.allowedInstances ?? null,
      mustChangePassword: data.mustChangePassword,
    };
    authenticated.value = true;
    return true;
  } catch {
    authenticated.value = false;
    return false;
  } finally {
    sessionRestoring.value = false;
  }
}

export async function logout(): Promise<void> {
  const token = jwtToken.value;
  authenticated.value = false;
  jwtToken.value = '';
  try {
    localStorage.removeItem(TOKEN_STORAGE_KEY);
  } catch {
    /* ignore */
  }
  if (token) {
    try {
      await fetch('/api/auth/logout', {
        method: 'POST',
        headers: { Authorization: `Bearer ${token}` },
      });
    } catch {
      /* ignore */
    }
  }
}

export function setToken(token: string) {
  jwtToken.value = token;
  try {
    localStorage.setItem(TOKEN_STORAGE_KEY, token);
  } catch {
    /* ignore */
  }
}

export function useApi() {
  return {
    jwtToken,
    authenticated,
    sessionRestoring,
    currentUser,
    api,
    login,
    loadAuthMe,
    restoreSession,
    logout,
    setToken,
  };
}
