use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Settings {
    pub sleep_seconds: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sleep_seconds: 3600,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServerCfg {
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub readonly_api_key: String,
    /// Mail requests allowed per minute per key identity (full and
    /// readonly counted separately). Zero disables the limit.
    #[serde(default = "default_mail_rate_limit")]
    pub mail_rate_limit_per_minute: u64,
}

fn default_mail_rate_limit() -> u64 {
    60
}

impl Default for ServerCfg {
    fn default() -> Self {
        ServerCfg {
            host: String::from("127.0.0.1"),
            port: 8787,
            api_key: String::new(),
            readonly_api_key: String::new(),
            mail_rate_limit_per_minute: default_mail_rate_limit(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TodayCfg {
    pub web_origin: String,
    pub api_origin: String,
    pub token_audience: String,
    pub app_version: String,
    pub app_build: u64,
    pub poll_interval_ms: u64,
    pub poll_timeout_seconds: u64,
}

impl Default for TodayCfg {
    fn default() -> Self {
        TodayCfg {
            web_origin: String::from("https://today.ai"),
            api_origin: String::from("https://today.ai/api/cloud"),
            token_audience: String::from("https://api.today.ai"),
            app_version: String::from("1.29.1"),
            app_build: 3428,
            poll_interval_ms: 1200,
            poll_timeout_seconds: 240,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MailCfg {
    pub list_cache_seconds: u64,
    pub detail_cache_seconds: u64,
}

impl Default for MailCfg {
    fn default() -> Self {
        MailCfg {
            list_cache_seconds: 30,
            detail_cache_seconds: 300,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub server: ServerCfg,
    #[serde(default)]
    pub today: TodayCfg,
    #[serde(default)]
    pub mail: MailCfg,
}

impl Config {
    pub fn load() -> AppResult<Config> {
        Self::from_path(Path::new(crate::support::consts::CONFIG_FILE))
    }

    pub fn from_path(path: &Path) -> AppResult<Config> {
        let text = std::fs::read_to_string(path).map_err(|err| {
            AppError::io(format!("{} could not be read: {}", path.display(), err))
        })?;
        serde_json::from_str(&text)
            .map_err(|err| AppError::json(format!("{} is not valid: {}", path.display(), err)))
    }

    pub fn user_agent(&self) -> String {
        format!(
            "Today/{} Version/{} Build/{} Device/(Linux; Android 15) NetType/WIFI",
            self.today.app_version, self.today.app_version, self.today.app_build
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_reported() {
        let out = Config::from_path(Path::new("/nonexistent/config.json"));
        assert!(out.is_err());
    }

    #[test]
    fn the_default_config_carries_the_rules_values() {
        let cfg = Config::default();
        assert_eq!(cfg.settings.sleep_seconds, 3600);
        assert_eq!(cfg.server.port, 8787);
    }
}
