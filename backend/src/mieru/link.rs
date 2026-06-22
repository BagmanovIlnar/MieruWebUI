use crate::models::{PortBinding, ProxyUser, ServerSettingsParsed};

use super::host::format_server_host;

pub fn build_simple_link(user: &ProxyUser, settings: &ServerSettingsParsed) -> anyhow::Result<String> {
    if settings.server_address.is_empty() {
        anyhow::bail!("server address is not configured");
    }
    if settings.port_bindings.is_empty() {
        anyhow::bail!("port bindings are not configured");
    }

    let username = urlencoding::encode(&user.name);
    let password = urlencoding::encode(&user.password);
    let host = format_server_host(&settings.server_address);

    let mut params = Vec::new();

    for binding in &settings.port_bindings {
        append_port(params.as_mut(), binding);
    }

    params.push(format!("profile={}", urlencoding::encode(&settings.profile_name)));
    params.push(format!("mtu={}", settings.mtu));
    params.push(format!(
        "multiplexing={}",
        urlencoding::encode(&settings.multiplexing)
    ));
    params.push(format!(
        "handshake-mode={}",
        urlencoding::encode(&settings.handshake_mode)
    ));

    for binding in &settings.port_bindings {
        params.push(format!(
            "protocol={}",
            urlencoding::encode(&binding.protocol)
        ));
    }

    Ok(format!(
        "mierus://{username}:{password}@{host}?{}",
        params.join("&")
    ))
}

fn append_port(params: &mut Vec<String>, binding: &PortBinding) {
    if let Some(port) = binding.port {
        params.push(format!("port={port}"));
    } else if let Some(range) = &binding.port_range {
        params.push(format!("port={}", urlencoding::encode(range)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PortBinding, ProxyUser, ServerSettingsParsed};

    #[test]
    fn builds_simple_link_with_official_param_order() {
        let user = ProxyUser {
            id: "1".into(),
            name: "testuser".into(),
            password: "secret".into(),
            note: None,
            allow_private_ip: false,
            allow_loopback_ip: false,
            created_at: "".into(),
            updated_at: "".into(),
        };
        let settings = ServerSettingsParsed {
            id: 1,
            server_address: "1.2.3.4".into(),
            profile_name: "default".into(),
            port_bindings: vec![PortBinding {
                port: Some(2027),
                port_range: None,
                protocol: "TCP".into(),
            }],
            mtu: 1400,
            multiplexing: "MULTIPLEXING_LOW".into(),
            handshake_mode: "HANDSHAKE_STANDARD".into(),
            logging_level: "INFO".into(),
            last_mita_applied_at: None,
            last_mita_apply_status: None,
        };

        let link = build_simple_link(&user, &settings).unwrap();
        assert!(link.starts_with("mierus://testuser:secret@1.2.3.4?"));
        assert!(link.contains("port=2027&profile=default"));
        assert!(link.ends_with("&protocol=TCP"));
    }
}
