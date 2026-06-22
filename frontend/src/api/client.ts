import axios from 'axios'
import { computed, ref } from 'vue'
import type {
  AdminInfo,
  LoginResponse,
  MitaInfoResponse,
  MitaStatusResponse,
  ProxyUser,
  ServerSettings,
  SettingsResponse,
  UserDetailResponse,
  UserResponse,
} from './types'

const TOKEN_KEY = 'mieru_token'

const tokenRef = ref<string | null>(localStorage.getItem(TOKEN_KEY))

export const isAuthenticated = computed(() => !!tokenRef.value)

export const api = axios.create({
  baseURL: '/api',
})

api.interceptors.request.use((config) => {
  const token = tokenRef.value
  if (token) {
    config.headers.Authorization = `Bearer ${token}`
  }
  return config
})

api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      clearToken()
      if (!window.location.pathname.startsWith('/login')) {
        window.location.href = '/login'
      }
    }
    return Promise.reject(error)
  },
)

export function setToken(token: string) {
  tokenRef.value = token
  localStorage.setItem(TOKEN_KEY, token)
}

export function clearToken() {
  tokenRef.value = null
  localStorage.removeItem(TOKEN_KEY)
}

export function getToken() {
  return tokenRef.value
}

export async function login(username: string, password: string) {
  const { data } = await api.post<LoginResponse>('/auth/login', { username, password })
  setToken(data.token)
  return data
}

export async function fetchMe() {
  const { data } = await api.get<AdminInfo>('/auth/me')
  return data
}

export async function fetchUsers() {
  const { data } = await api.get<ProxyUser[]>('/users')
  return data
}

export async function createUser(payload: { name: string; password: string; note?: string }) {
  const { data } = await api.post<UserResponse>('/users', payload)
  return data
}

export async function fetchUser(id: string) {
  const { data } = await api.get<UserDetailResponse>(`/users/${id}`)
  return data
}

export async function updateUser(
  id: string,
  payload: { name: string; password: string; note?: string },
) {
  const { data } = await api.put<UserResponse>(`/users/${id}`, payload)
  return data
}

export async function deleteUser(id: string) {
  const { data } = await api.delete(`/users/${id}`)
  return data
}

export async function fetchSettings() {
  const { data } = await api.get<SettingsResponse>('/settings')
  const { mita_sync: _mitaSync, ...settings } = data
  return settings
}

export async function updateSettings(settings: Omit<ServerSettings, 'id' | 'last_mita_applied_at' | 'last_mita_apply_status'>) {
  const { data } = await api.put<SettingsResponse>('/settings', settings)
  return data
}

export async function fetchMitaInfo() {
  const { data } = await api.get<MitaInfoResponse>('/mita/info')
  return data
}

export async function fetchMitaStatus() {
  const { data } = await api.get<MitaStatusResponse>('/mita/status')
  return data
}

export async function exportMitaConfig() {
  const { data } = await api.get('/mita/export', { responseType: 'blob' })
  return data as Blob
}

export async function exportUserClashConfig(userId: string) {
  const { data, headers } = await api.get(`/users/${userId}/clash.yaml`, {
    responseType: 'blob',
  })

  const disposition = headers['content-disposition'] as string | undefined
  const match = disposition?.match(/filename="([^"]+)"/)
  const filename = match?.[1] ?? 'mieru_clash.yaml'

  return { blob: data as Blob, filename }
}
