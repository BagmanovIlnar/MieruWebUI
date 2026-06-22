export interface LoginResponse {
  token: string
  expires_at: string
}

export interface AdminInfo {
  username: string
}

export interface PortBinding {
  port?: number
  portRange?: string
  protocol: string
}

export interface ProxyUser {
  id: string
  name: string
  password: string
  note?: string | null
  allow_private_ip: boolean
  allow_loopback_ip: boolean
  created_at: string
  updated_at: string
}

export interface MitaSyncResult {
  ok: boolean
  applied_at?: string | null
  error?: string | null
}

export interface UserResponse {
  id: string
  name: string
  password: string
  note?: string | null
  allow_private_ip: boolean
  allow_loopback_ip: boolean
  created_at: string
  updated_at: string
  connection_link?: string | null
  mita_sync: MitaSyncResult
}

export interface UserDetailResponse extends ProxyUser {
  connection_link?: string | null
  sn_connection_link?: string | null
  subscription_url: string
  clash_config_url: string
  clash_config_yaml?: string | null
}

export interface ServerSettings {
  id: number
  server_address: string
  profile_name: string
  port_bindings: PortBinding[]
  mtu: number
  multiplexing: string
  handshake_mode: string
  logging_level: string
  last_mita_applied_at?: string | null
  last_mita_apply_status?: string | null
}

export type SettingsResponse = ServerSettings & {
  mita_sync?: MitaSyncResult | null
}

export interface MitaStatusResponse {
  last_mita_applied_at?: string | null
  last_mita_apply_status?: string | null
}

export interface MitaInfoResponse {
  installed: boolean
  version?: string | null
  bin_path: string
  error?: string | null
}
