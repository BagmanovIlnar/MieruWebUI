use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ProxyUser {
    pub id: String,
    pub name: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub allow_private_ip: bool,
    pub allow_loopback_ip: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateUserRequest {
    pub name: String,
    pub password: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserRequest {
    pub name: String,
    pub password: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    #[serde(flatten)]
    pub user: ProxyUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_link: Option<String>,
    pub mita_sync: MitaSyncResult,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserDetailResponse {
    #[serde(flatten)]
    pub user: ProxyUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sn_connection_link: Option<String>,
    pub subscription_url: String,
    pub clash_config_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clash_config_yaml: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PortBinding {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(rename = "portRange", skip_serializing_if = "Option::is_none")]
    pub port_range: Option<String>,
    pub protocol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ServerSettings {
    pub id: i64,
    pub server_address: String,
    pub profile_name: String,
    pub port_bindings: String,
    pub mtu: i64,
    pub multiplexing: String,
    pub handshake_mode: String,
    pub logging_level: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_mita_applied_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_mita_apply_status: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateSettingsRequest {
    pub server_address: String,
    pub profile_name: String,
    pub port_bindings: Vec<PortBinding>,
    pub mtu: i64,
    pub multiplexing: String,
    pub handshake_mode: String,
    pub logging_level: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SettingsResponse {
    #[serde(flatten)]
    pub settings: ServerSettingsParsed,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mita_sync: Option<MitaSyncResult>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ServerSettingsParsed {
    pub id: i64,
    pub server_address: String,
    pub profile_name: String,
    pub port_bindings: Vec<PortBinding>,
    pub mtu: i64,
    pub multiplexing: String,
    pub handshake_mode: String,
    pub logging_level: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_mita_applied_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_mita_apply_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MitaSyncResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MitaStatusResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_mita_applied_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_mita_apply_status: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MitaInfoResponse {
    pub installed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub bin_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminInfo {
    pub username: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MitaConfigJson {
    #[serde(rename = "portBindings")]
    pub port_bindings: Vec<PortBinding>,
    pub users: Vec<MitaUser>,
    #[serde(rename = "loggingLevel")]
    pub logging_level: String,
    pub mtu: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MitaUser {
    pub name: String,
    pub password: String,
    #[serde(rename = "allowPrivateIP", skip_serializing_if = "std::ops::Not::not")]
    pub allow_private_ip: bool,
    #[serde(rename = "allowLoopbackIP", skip_serializing_if = "std::ops::Not::not")]
    pub allow_loopback_ip: bool,
}

pub fn new_user_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

impl PortBinding {
    pub fn normalized(&self) -> Self {
        let port_range = self
            .port_range
            .as_ref()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        if port_range.is_some() {
            Self {
                port: None,
                port_range,
                protocol: self.protocol.clone(),
            }
        } else {
            Self {
                port: self.port,
                port_range: None,
                protocol: self.protocol.clone(),
            }
        }
    }
}

pub fn normalize_port_bindings(bindings: Vec<PortBinding>) -> Vec<PortBinding> {
    bindings
        .into_iter()
        .map(|binding| binding.normalized())
        .filter(|binding| binding.port.is_some() || binding.port_range.is_some())
        .collect()
}

impl ServerSettings {
    pub fn parse_bindings(&self) -> anyhow::Result<Vec<PortBinding>> {
        let bindings: Vec<PortBinding> = serde_json::from_str(&self.port_bindings)?;
        Ok(normalize_port_bindings(bindings))
    }

    pub fn to_parsed(&self) -> anyhow::Result<ServerSettingsParsed> {
        Ok(ServerSettingsParsed {
            id: self.id,
            server_address: self.server_address.clone(),
            profile_name: self.profile_name.clone(),
            port_bindings: self.parse_bindings()?,
            mtu: self.mtu,
            multiplexing: self.multiplexing.clone(),
            handshake_mode: self.handshake_mode.clone(),
            logging_level: self.logging_level.clone(),
            last_mita_applied_at: self.last_mita_applied_at.clone(),
            last_mita_apply_status: self.last_mita_apply_status.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_port_or_range_exclusively() {
        let binding = PortBinding {
            port: Some(444),
            port_range: Some("".into()),
            protocol: "TCP".into(),
        };
        let normalized = binding.normalized();
        assert_eq!(normalized.port, Some(444));
        assert!(normalized.port_range.is_none());

        let range_binding = PortBinding {
            port: Some(444),
            port_range: Some("2012-2022".into()),
            protocol: "TCP".into(),
        };
        let normalized_range = range_binding.normalized();
        assert!(normalized_range.port.is_none());
        assert_eq!(normalized_range.port_range.as_deref(), Some("2012-2022"));
    }
}
