use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoredSession {
    pub email: String,
    pub cookie: String,
    pub device_id: String,
    pub uid: String,
}

pub fn load_session() -> Option<StoredSession> {
    let text = std::fs::read_to_string(crate::support::consts::SESSION_FILE).ok()?;
    let stored: StoredSession = serde_json::from_str(&text).ok()?;
    if stored.cookie.trim().is_empty() {
        return None;
    }
    Some(stored)
}

pub fn save_session(session: &StoredSession) -> AppResult<()> {
    let path = Path::new(crate::support::consts::SESSION_FILE);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text = serde_json::to_string_pretty(session)
        .map_err(|err| AppError::json(format!("the session could not be encoded: {}", err)))?;
    {
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(path)
            .map_err(|err| AppError::io(format!("the session could not be saved: {}", err)))?;
        file.write_all(text.as_bytes())
            .map_err(|err| AppError::io(format!("the session could not be saved: {}", err)))?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn clear_session() {
    let _ = std::fs::remove_file(crate::support::consts::SESSION_FILE);
}

pub fn save_pending_email(email: &str) -> AppResult<()> {
    let path = Path::new(crate::support::consts::PENDING_FILE);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(path, email.trim())
        .map_err(|err| AppError::io(format!("the pending email could not be saved: {}", err)))
}

pub fn load_pending_email() -> Option<String> {
    let text = std::fs::read_to_string(crate::support::consts::PENDING_FILE).ok()?;
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}
