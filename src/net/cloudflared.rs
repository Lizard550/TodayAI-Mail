use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelState {
    pub pid: u32,
    pub port: u16,
    pub url: String,
}

pub fn read_state() -> Option<TunnelState> {
    let text = std::fs::read_to_string(crate::support::consts::TUNNEL_STATE).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_state(state: &TunnelState) -> AppResult<()> {
    let path = Path::new(crate::support::consts::TUNNEL_STATE);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text =
        serde_json::to_string_pretty(state).map_err(|err| AppError::json(err.to_string()))?;
    std::fs::write(path, text).map_err(|err| AppError::io(err.to_string()))
}

pub fn clear_state() {
    let _ = std::fs::remove_file(crate::support::consts::TUNNEL_STATE);
}

pub fn find_link(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(index) = rest.find("https://") {
        let candidate = &rest[index..];
        let end = candidate
            .find(|ch: char| ch.is_whitespace() || ch == '"' || ch == '\'')
            .unwrap_or(candidate.len());
        let url = &candidate[..end];
        if url.contains("trycloudflare.com") {
            return Some(url.to_string());
        }
        rest = &candidate[8..];
    }
    None
}

pub async fn ensure_bin() -> AppResult<()> {
    let bin = crate::support::consts::CLOUDFLARED_BIN;
    if Path::new(bin).exists() {
        return Ok(());
    }
    let (os, ext) = if cfg!(target_os = "windows") {
        ("windows", ".exe")
    } else if cfg!(target_os = "macos") {
        ("darwin", "")
    } else {
        ("linux", "")
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86") {
        "386"
    } else {
        "amd64"
    };
    let name = format!("cloudflared-{}-{}{}", os, arch, ext);
    let url = format!(
        "https://github.com/cloudflare/cloudflared/releases/latest/download/{}",
        name
    );
    let parent = Path::new(bin).parent().ok_or_else(|| {
        AppError::config(String::from("the cloudflared path has no parent"))
    })?;
    std::fs::create_dir_all(parent)
        .map_err(|err| AppError::io(format!("the bin folder could not be created: {}", err)))?;
    let response = reqwest::get(&url)
        .await
        .map_err(|err| AppError::upstream(format!("cloudflared download failed: {}", err)))?;
    if !response.status().is_success() {
        return Err(AppError::upstream(format!(
            "cloudflared download answered status {} for {}",
            response.status().as_u16(),
            url
        )));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|err| AppError::upstream(format!("cloudflared download failed: {}", err)))?;
    std::fs::write(bin, &bytes)
        .map_err(|err| AppError::io(format!("cloudflared could not be saved: {}", err)))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(bin, std::fs::Permissions::from_mode(0o755));
    }
    crate::support::log::lg(&format!(
        "cloudflared {} was downloaded for {} {}",
        ext.replace('.', " build "),
        os,
        arch
    ));
    Ok(())
}

pub async fn start(port: u16) -> AppResult<String> {
    if let Some(state) = status() {
        return Ok(state.url);
    }
    let bin = crate::support::consts::CLOUDFLARED_BIN;
    ensure_bin().await?;
    if !Path::new(bin).exists() {
        return Err(AppError::config(format!(
            "{} is missing, download cloudflared first",
            bin
        )));
    }
    if let Some(parent) = Path::new(crate::support::consts::TUNNEL_LOG).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let log = File::create(crate::support::consts::TUNNEL_LOG)
        .map_err(|err| AppError::io(format!("the tunnel log could not be created: {}", err)))?;
    let log_err = log
        .try_clone()
        .map_err(|err| AppError::io(err.to_string()))?;
    let url = format!("http://127.0.0.1:{}", port);
    let child = Command::new(bin)
        .args(["tunnel", "--no-autoupdate", "--url", &url])
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err))
        .stdin(Stdio::null())
        .spawn()
        .map_err(|err| AppError::io(format!("the tunnel process could not start: {}", err)))?;
    let pid = child.id();
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        if let Ok(text) = std::fs::read_to_string(crate::support::consts::TUNNEL_LOG) {
            if let Some(link) = find_link(&text) {
                write_state(&TunnelState {
                    pid,
                    port,
                    url: link.clone(),
                })?;
                return Ok(link);
            }
        }
    }
    let _ = Command::new("kill").arg(pid.to_string()).status();
    Err(AppError::http(String::from(
        "the tunnel link did not appear in time",
    )))
}

pub fn stop() -> AppResult<()> {
    if let Some(state) = read_state() {
        let _ = Command::new("kill").arg(state.pid.to_string()).status();
    }
    clear_state();
    Ok(())
}

pub fn status() -> Option<TunnelState> {
    let state = read_state()?;
    if !process_alive(state.pid) {
        clear_state();
        return None;
    }
    Some(state)
}

fn process_alive(pid: u32) -> bool {
    #[cfg(unix)]
    {
        std::path::Path::new(&format!("/proc/{}", pid)).exists()
    }
    #[cfg(not(unix))]
    {
        Command::new("tasklist")
            .args(["/fi", &format!("pid eq {}", pid)])
            .output()
            .map(|result| !String::from_utf8_lossy(&result.stdout).contains("INFO:"))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quick_tunnel_link_is_parsed() {
        let text = "2026 INF Your quick Tunnel has been created https://soft-words-try.trycloudflare.com ready";
        assert_eq!(
            find_link(text).as_deref(),
            Some("https://soft-words-try.trycloudflare.com")
        );
    }
}
