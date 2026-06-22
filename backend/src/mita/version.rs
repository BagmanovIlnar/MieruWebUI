use std::path::Path;
use std::process::Command;

use crate::models::MitaInfoResponse;

pub fn detect_mita(bin: &str) -> MitaInfoResponse {
    let resolved = resolve_binary(bin);

    let Some(resolved_path) = resolved else {
        return MitaInfoResponse {
            installed: false,
            version: None,
            bin_path: bin.to_string(),
            error: Some(format!("mita не найден: {bin}")),
        };
    };

    match run_version(&resolved_path) {
        Ok(version) => MitaInfoResponse {
            installed: true,
            version: Some(version),
            bin_path: resolved_path,
            error: None,
        },
        Err(error) => MitaInfoResponse {
            installed: false,
            version: None,
            bin_path: resolved_path,
            error: Some(error),
        },
    }
}

fn resolve_binary(bin: &str) -> Option<String> {
    let path = Path::new(bin);
    if path.is_absolute() || bin.contains('/') {
        return path.exists().then(|| bin.to_string());
    }

    let output = Command::new("which").arg(bin).output().ok()?;
    if !output.status.success() {
        return None;
    }

    let found = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if found.is_empty() {
        None
    } else {
        Some(found)
    }
}

fn run_version(bin: &str) -> Result<String, String> {
    let output = Command::new(bin)
        .arg("version")
        .output()
        .map_err(|e| format!("не удалось запустить {bin}: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = if stdout.trim().is_empty() {
        stderr.to_string()
    } else {
        format!("{stdout}{stderr}")
    };

    if !output.status.success() && combined.trim().is_empty() {
        return Err(format!("команда `{bin} version` завершилась с ошибкой"));
    }

    let version = parse_version(&combined);
    if version.is_empty() {
        return Err("не удалось распознать версию mita".to_string());
    }

    Ok(version)
}

fn parse_version(output: &str) -> String {
    let line = output.lines().find(|l| !l.trim().is_empty()).unwrap_or(output);

    for token in line.split_whitespace() {
        let t = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-');
        let ver = t.strip_prefix('v').unwrap_or(t);
        if ver
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
            && ver.contains('.')
        {
            return ver.to_string();
        }
    }

    line.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::parse_version;

    #[test]
    fn parses_semver_from_output() {
        assert_eq!(parse_version("mita version 3.34.0"), "3.34.0");
        assert_eq!(parse_version("v3.29.0"), "3.29.0");
    }
}
