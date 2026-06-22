use std::path::PathBuf;
use std::process::Command;

use chrono::Utc;
use sqlx::SqlitePool;

use crate::config::AppConfig;
use crate::models::{
    MitaConfigJson, MitaSyncResult, MitaUser, PortBinding, ProxyUser, ServerSettings,
};

pub fn build_mita_config(
    users: &[ProxyUser],
    settings: &ServerSettings,
    port_bindings: &[PortBinding],
) -> MitaConfigJson {
    MitaConfigJson {
        port_bindings: port_bindings.to_vec(),
        users: users
            .iter()
            .map(|u| MitaUser {
                name: u.name.clone(),
                password: u.password.clone(),
                allow_private_ip: u.allow_private_ip,
                allow_loopback_ip: u.allow_loopback_ip,
            })
            .collect(),
        logging_level: settings.logging_level.clone(),
        mtu: settings.mtu,
    }
}

pub async fn sync_to_mita(pool: &SqlitePool, config: &AppConfig) -> MitaSyncResult {
    match sync_to_mita_inner(pool, config).await {
        Ok(result) => result,
        Err(e) => {
            let error = e.to_string();
            let _ = update_mita_status(pool, false, &error).await;
            MitaSyncResult {
                ok: false,
                applied_at: None,
                error: Some(error),
            }
        }
    }
}

async fn sync_to_mita_inner(pool: &SqlitePool, config: &AppConfig) -> anyhow::Result<MitaSyncResult> {
    let users: Vec<ProxyUser> = sqlx::query_as("SELECT * FROM proxy_users ORDER BY name")
        .fetch_all(pool)
        .await?;

    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(pool)
        .await?;

    let port_bindings = settings.parse_bindings()?;
    let mita_config = build_mita_config(&users, &settings, &port_bindings);

    std::fs::create_dir_all(&config.data_dir)?;
    let config_path: PathBuf = config.data_dir.join("mita_apply.json");
    let json = serde_json::to_string_pretty(&mita_config)?;
    std::fs::write(&config_path, &json)?;

    run_mita_command(&config.mita_bin_path, &["apply", "config", config_path.to_str().unwrap()])?;
    run_mita_command(&config.mita_bin_path, &["reload"])?;

    let applied_at = Utc::now().to_rfc3339();
    update_mita_status(pool, true, "success").await?;

    Ok(MitaSyncResult {
        ok: true,
        applied_at: Some(applied_at),
        error: None,
    })
}

fn run_mita_command(bin: &str, args: &[&str]) -> anyhow::Result<()> {
    let output = Command::new(bin).args(args).output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        anyhow::bail!(
            "mita command failed: {}{}",
            stderr,
            if stdout.is_empty() {
                String::new()
            } else {
                format!(" ({stdout})")
            }
        );
    }

    Ok(())
}

async fn update_mita_status(pool: &SqlitePool, ok: bool, message: &str) -> anyhow::Result<()> {
    let applied_at = if ok {
        Some(Utc::now().to_rfc3339())
    } else {
        None
    };
    let status = if ok {
        "success".to_string()
    } else {
        format!("error: {message}")
    };

    sqlx::query(
        "UPDATE server_settings SET last_mita_applied_at = ?, last_mita_apply_status = ? WHERE id = 1",
    )
    .bind(applied_at)
    .bind(status)
    .execute(pool)
    .await?;

    Ok(())
}
