use serde::Serialize;

use crate::models::{PortBinding, ProxyUser, ServerSettingsParsed};

use super::host::format_server_host;

#[derive(Debug, Serialize)]
struct ClashConfig {
    proxies: Vec<ClashProxy>,
}

#[derive(Debug, Serialize)]
struct ClashProxy {
    name: String,
    #[serde(rename = "type")]
    proxy_type: String,
    server: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    port: Option<u16>,
    #[serde(rename = "port-range", skip_serializing_if = "Option::is_none")]
    port_range: Option<String>,
    transport: String,
    udp: bool,
    username: String,
    password: String,
    multiplexing: String,
    #[serde(rename = "handshake-mode", skip_serializing_if = "Option::is_none")]
    handshake_mode: Option<String>,
}

pub fn build_clash_subscription(
    users: &[ProxyUser],
    settings: &ServerSettingsParsed,
) -> anyhow::Result<String> {
    if settings.server_address.is_empty() {
        anyhow::bail!("server address is not configured");
    }
    if settings.port_bindings.is_empty() {
        anyhow::bail!("port bindings are not configured");
    }

    let mut proxies = Vec::new();
    for user in users {
        proxies.extend(build_user_proxies(user, settings)?);
    }

    let config = ClashConfig { proxies };
    Ok(serde_yaml::to_string(&config)?)
}

pub fn build_clash_config_for_user(
    user: &ProxyUser,
    settings: &ServerSettingsParsed,
) -> anyhow::Result<String> {
    build_clash_subscription(std::slice::from_ref(user), settings)
}

pub fn clash_config_filename(username: &str) -> String {
    let safe: String = username
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let safe = safe.trim_matches('_');
    if safe.is_empty() {
        "mieru_clash.yaml".into()
    } else {
        format!("{safe}_clash.yaml")
    }
}

fn build_user_proxies(
    user: &ProxyUser,
    settings: &ServerSettingsParsed,
) -> anyhow::Result<Vec<ClashProxy>> {
    let multi_binding = settings.port_bindings.len() > 1;

    settings
        .port_bindings
        .iter()
        .map(|binding| {
            let name = proxy_name(user, binding, multi_binding);
            let (port, port_range) = binding_endpoints(binding)?;

            Ok(ClashProxy {
                name,
                proxy_type: "mieru".into(),
                server: format_server_host(&settings.server_address),
                port,
                port_range,
                transport: binding.protocol.clone(),
                udp: true,
                username: user.name.clone(),
                password: user.password.clone(),
                multiplexing: settings.multiplexing.clone(),
                handshake_mode: if settings.handshake_mode == "HANDSHAKE_STANDARD" {
                    None
                } else {
                    Some(settings.handshake_mode.clone())
                },
            })
        })
        .collect()
}

fn proxy_name(user: &ProxyUser, binding: &PortBinding, multi_binding: bool) -> String {
    if !multi_binding {
        return user.name.clone();
    }

    let port_label = binding
        .port
        .map(|p| p.to_string())
        .or_else(|| binding.port_range.clone())
        .unwrap_or_else(|| "unknown".into());

    format!("{}:{}/{}", user.name, port_label, binding.protocol)
}

fn binding_endpoints(binding: &PortBinding) -> anyhow::Result<(Option<u16>, Option<String>)> {
    match (binding.port, binding.port_range.as_deref()) {
        (Some(port), None) => Ok((Some(port), None)),
        (None, Some(range)) if !range.is_empty() => Ok((None, Some(range.to_string()))),
        (Some(_), Some(_)) => anyhow::bail!("port binding cannot set both port and portRange"),
        _ => anyhow::bail!("port binding must set port or portRange"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PortBinding, ProxyUser, ServerSettingsParsed};

    fn sample_settings() -> ServerSettingsParsed {
        ServerSettingsParsed {
            id: 1,
            server_address: "144.31.71.142".into(),
            profile_name: "default".into(),
            port_bindings: vec![PortBinding {
                port: Some(444),
                port_range: None,
                protocol: "TCP".into(),
            }],
            mtu: 1400,
            multiplexing: "MULTIPLEXING_HIGH".into(),
            handshake_mode: "HANDSHAKE_STANDARD".into(),
            logging_level: "INFO".into(),
            last_mita_applied_at: None,
            last_mita_apply_status: None,
        }
    }

    fn sample_user() -> ProxyUser {
        ProxyUser {
            id: "1".into(),
            name: "macos-ilnar".into(),
            password: "eWEgWvb9ZPWkp4bQpkvm".into(),
            note: None,
            allow_private_ip: false,
            allow_loopback_ip: false,
            created_at: "".into(),
            updated_at: "".into(),
        }
    }

    #[test]
    fn builds_clash_yaml_subscription() {
        let yaml = build_clash_subscription(&[sample_user()], &sample_settings()).unwrap();

        assert!(yaml.contains("proxies:"));
        assert!(yaml.contains("type: mieru"));
        assert!(yaml.contains("server: 144.31.71.142"));
        assert!(yaml.contains("port: 444"));
        assert!(yaml.contains("transport: TCP"));
        assert!(yaml.contains("udp: true"));
        assert!(yaml.contains("name: macos-ilnar"));
        assert!(yaml.contains("username: macos-ilnar"));
        assert!(yaml.contains("password: eWEgWvb9ZPWkp4bQpkvm"));
        assert!(yaml.contains("multiplexing: MULTIPLEXING_HIGH"));
    }
}
