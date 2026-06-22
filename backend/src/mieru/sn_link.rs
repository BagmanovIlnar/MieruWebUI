use std::io::Write;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use flate2::Compression;
use flate2::write::ZlibEncoder;

use crate::models::{ProxyUser, ServerSettingsParsed};

use super::host::format_server_host;

pub fn build_sn_link(user: &ProxyUser, settings: &ServerSettingsParsed) -> anyhow::Result<String> {
    if settings.server_address.is_empty() {
        anyhow::bail!("server address is not configured");
    }

    let binding = settings
        .port_bindings
        .first()
        .ok_or_else(|| anyhow::anyhow!("port bindings are not configured"))?;
    let port = binding
        .port
        .ok_or_else(|| anyhow::anyhow!("sn link requires a single port, not port range"))?;

    let payload = build_payload(
        &format_server_host(&settings.server_address),
        port,
        &binding.protocol,
        &user.name,
        &user.password,
    );
    let compressed = deflate_zlib(&payload)?;
    Ok(format!("sn://mieru?{}", URL_SAFE_NO_PAD.encode(compressed)))
}

fn build_payload(
    server: &str,
    port: u16,
    protocol: &str,
    username: &str,
    password: &str,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0i32.to_le_bytes());
    bytes.extend_from_slice(&write_kryo_ascii(server));
    bytes.extend_from_slice(&(port as i32).to_le_bytes());
    bytes.extend_from_slice(&write_kryo_ascii(protocol));
    bytes.extend_from_slice(&write_kryo_ascii(username));
    bytes.extend_from_slice(&write_kryo_ascii(password));
    bytes.extend_from_slice(&1i32.to_le_bytes());
    bytes.extend_from_slice(&write_kryo_ascii("mieru"));
    bytes.push(0x81);
    bytes.push(0x81);
    bytes
}

fn write_kryo_ascii(value: &str) -> Vec<u8> {
    let mut bytes: Vec<u8> = if value.is_empty() {
        vec![b' ']
    } else {
        value.as_bytes().to_vec()
    };
    let last = bytes.len() - 1;
    bytes[last] |= 0x80;
    bytes
}

fn deflate_zlib(input: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::none());
    encoder.write_all(input)?;
    Ok(encoder.finish()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PortBinding, ProxyUser, ServerSettingsParsed};

    #[test]
    fn builds_sn_link() {
        let user = ProxyUser {
            id: "1".into(),
            name: "macos-ilnar".into(),
            password: "secret".into(),
            note: None,
            allow_private_ip: false,
            allow_loopback_ip: false,
            created_at: "".into(),
            updated_at: "".into(),
        };
        let settings = ServerSettingsParsed {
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
        };

        let link = build_sn_link(&user, &settings).unwrap();
        assert!(link.starts_with("sn://mieru?"));
    }
}
