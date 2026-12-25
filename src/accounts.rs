//! Persistent map of Today accounts and the Gmail accounts connected to
//! each of them, stored in `database/accounts.json`.
//!
//! This file is the routing table for the whole server. The panel and the
//! mail endpoints read it instead of asking the Today connector api, so
//! opening the panel or switching tabs never hits Today. The connector
//! api is only called when something actually changes: a Today account
//! finishes logging in, a Gmail connect succeeds through the panel, or
//! the operator presses the refresh button on one account. A disconnect
//! updates the map locally because the connection id is already known.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::support::error::{AppError, AppResult};
use crate::today::session::StoredSession;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct GmailConnection {
    pub email: String,
    #[serde(rename = "connectionId", default)]
    pub connection_id: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub status: String,
    #[serde(rename = "connectedAt", default)]
    pub connected_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TodayAccount {
    /// Local id, stable for the life of the entry, for example today-1.
    /// The encrypted session file is named after it.
    pub id: String,
    /// The Today account email the operator logged in with.
    pub email: String,
    #[serde(default)]
    pub gmail: Vec<GmailConnection>,
    /// Slot limit reported by the connector api, null until first check.
    #[serde(default)]
    pub max_google_accounts: Option<i64>,
    #[serde(default)]
    pub current_google_accounts: Option<i64>,
    /// RFC 3339 time of the last connector check, null when the entry
    /// has never been checked, for example right after migration.
    #[serde(default)]
    pub last_checked: Option<String>,
    /// Set passively when Today itself rejects this account session.
    /// No polling ever sets it, and a fresh login or a successful
    /// connector check clears it again.
    #[serde(default)]
    pub session_expired: bool,
    #[serde(default)]
    pub session_expired_at: Option<String>,
}

impl TodayAccount {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "email": self.email,
            "gmail_accounts": self.gmail.iter().map(|item| item.email.clone()).collect::<Vec<_>>(),
            "connections": self.gmail,
            "limits": {
                "max_google_accounts": self.max_google_accounts,
                "current_google_accounts": self.current_google_accounts,
            },
            "last_checked": self.last_checked,
            "session_expired": self.session_expired,
            "session_expired_at": self.session_expired_at,
        })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Registry {
    #[serde(default)]
    pub accounts: Vec<TodayAccount>,
}

impl Registry {
    pub fn load_from(path: &Path) -> Registry {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Registry>(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> AppResult<()> {
        self.save_to(Path::new(crate::support::consts::ACCOUNTS_FILE))
    }

    pub fn save_to(&self, path: &Path) -> AppResult<()> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|err| AppError::json(format!("the account map could not be encoded: {}", err)))?;
        // Temp file plus rename so a crash mid write never tears the map.
        let tmp: PathBuf = path.with_extension("tmp");
        std::fs::write(&tmp, text)
            .map_err(|err| AppError::io(format!("the account map could not be saved: {}", err)))?;
        std::fs::rename(&tmp, path)
            .map_err(|err| AppError::io(format!("the account map could not be saved: {}", err)))
    }

    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }

    pub fn first(&self) -> Option<&TodayAccount> {
        self.accounts.first()
    }

    pub fn get(&self, id: &str) -> Option<&TodayAccount> {
        self.accounts.iter().find(|item| item.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut TodayAccount> {
        self.accounts.iter_mut().find(|item| item.id == id)
    }

    fn next_id(&self) -> String {
        let mut highest = 0usize;
        for account in &self.accounts {
            if let Some(number) = account
                .id
                .strip_prefix("today-")
                .and_then(|rest| rest.parse::<usize>().ok())
            {
                highest = highest.max(number);
            }
        }
        format!("today-{}", highest + 1)
    }

    /// Insert a Today account, or return the existing entry when the same
    /// email logs in again so reconnecting never duplicates the account.
    pub fn upsert_today(&mut self, email: &str) -> String {
        let email = email.trim().to_lowercase();
        if let Some(found) = self
            .accounts
            .iter()
            .find(|item| item.email.eq_ignore_ascii_case(&email))
        {
            return found.id.clone();
        }
        let id = self.next_id();
        self.accounts.push(TodayAccount {
            id: id.clone(),
            email,
            ..Default::default()
        });
        id
    }

    pub fn remove(&mut self, id: &str) -> Option<TodayAccount> {
        let position = self.accounts.iter().position(|item| item.id == id)?;
        Some(self.accounts.remove(position))
    }

    /// Which Today account owns a Gmail address, according to the map.
    pub fn owner_of_gmail(&self, gmail: &str) -> Option<String> {
        let gmail = gmail.trim();
        if gmail.is_empty() {
            return None;
        }
        self.accounts
            .iter()
            .find(|account| {
                account
                    .gmail
                    .iter()
                    .any(|item| item.email.eq_ignore_ascii_case(gmail))
            })
            .map(|account| account.id.clone())
    }

    /// Which Today account owns a connector connection id.
    pub fn owner_of_connection(&self, connection_id: &str) -> Option<String> {
        let connection_id = connection_id.trim();
        if connection_id.is_empty() {
            return None;
        }
        self.accounts
            .iter()
            .find(|account| {
                account
                    .gmail
                    .iter()
                    .any(|item| item.connection_id == connection_id)
            })
            .map(|account| account.id.clone())
    }

    /// Drop one Gmail from the map after a disconnect. The connection id
    /// is known, so this needs no connector call. Returns the owner id.
    pub fn remove_connection(&mut self, connection_id: &str) -> Option<String> {
        let owner = self.owner_of_connection(connection_id)?;
        if let Some(account) = self.get_mut(&owner) {
            account
                .gmail
                .retain(|item| item.connection_id != connection_id.trim());
            if let Some(current) = account.current_google_accounts {
                account.current_google_accounts = Some((current - 1).max(0));
            }
        }
        Some(owner)
    }

    /// Replace one account entry with a fresh connector answer.
    pub fn apply_connector_answer(
        &mut self,
        id: &str,
        gmail: Vec<GmailConnection>,
        max_google_accounts: Option<i64>,
        current_google_accounts: Option<i64>,
        checked_at: String,
    ) -> bool {
        match self.get_mut(id) {
            Some(account) => {
                account.gmail = gmail;
                account.max_google_accounts = max_google_accounts;
                account.current_google_accounts = current_google_accounts;
                account.last_checked = Some(checked_at);
                // A connector answer proves the session is alive again.
                account.session_expired = false;
                account.session_expired_at = None;
                true
            }
            None => false,
        }
    }

    /// Mark one account session expired after Today rejected it.
    /// Returns true when the entry changed.
    pub fn mark_session_expired(&mut self, id: &str, at: String) -> bool {
        match self.get_mut(id) {
            Some(account) => {
                account.session_expired = true;
                account.session_expired_at = Some(at);
                true
            }
            None => false,
        }
    }

    pub fn clear_session_expired(&mut self, id: &str) -> bool {
        match self.get_mut(id) {
            Some(account) if account.session_expired => {
                account.session_expired = false;
                account.session_expired_at = None;
                true
            }
            _ => false,
        }
    }

    pub fn all_gmail(&self) -> Vec<String> {
        self.accounts
            .iter()
            .flat_map(|account| account.gmail.iter().map(|item| item.email.clone()))
            .collect()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "ok": true,
            "accounts": self.accounts.iter().map(|item| item.to_json()).collect::<Vec<_>>(),
            "gmail_accounts": self.all_gmail(),
        })
    }
}

/// Encrypted session file for one Today account.
pub fn session_path(id: &str) -> PathBuf {
    Path::new(crate::support::consts::SESSIONS_DIR).join(format!("{}.json", id))
}

pub fn load_account_session(id: &str, api_key: &str) -> Option<StoredSession> {
    crate::today::session::load_session_from(
        &session_path(id),
        Path::new(crate::support::consts::SESSION_KEY_FILE),
        api_key,
    )
}

pub fn save_account_session(id: &str, session: &StoredSession, api_key: &str) -> AppResult<()> {
    crate::today::session::save_session_to(
        &session_path(id),
        Path::new(crate::support::consts::SESSION_KEY_FILE),
        session,
        api_key,
    )
}

pub fn clear_account_session(id: &str) {
    let _ = std::fs::remove_file(session_path(id));
}

/// One time migration of the old single session file into the map as the
/// first Today account, without logging the operator out. The Gmail list
/// stays empty with last_checked null until the first refresh, because
/// migration itself must not call the connector api.
pub fn migrate_legacy_session(api_key: &str) -> Registry {
    migrate_legacy_session_from(
        Path::new(crate::support::consts::ACCOUNTS_FILE),
        Path::new(crate::support::consts::SESSION_FILE),
        Path::new(crate::support::consts::SESSIONS_DIR),
        Path::new(crate::support::consts::SESSION_KEY_FILE),
        api_key,
    )
}

pub fn migrate_legacy_session_from(
    accounts_path: &Path,
    legacy_path: &Path,
    sessions_dir: &Path,
    key_path: &Path,
    api_key: &str,
) -> Registry {
    let mut registry = Registry::load_from(accounts_path);
    if !registry.is_empty() {
        return registry;
    }
    let stored = match crate::today::session::load_session_from(legacy_path, key_path, api_key) {
        Some(stored) => stored,
        None => return registry,
    };
    let id = registry.upsert_today(&stored.email);
    let target = sessions_dir.join(format!("{}.json", id));
    if crate::today::session::save_session_to(&target, key_path, &stored, api_key).is_err() {
        return Registry::default();
    }
    if registry.save_to(accounts_path).is_err() {
        return Registry::default();
    }
    // The session now lives in the sessions folder. Removing the legacy
    // file stops a later empty map from resurrecting a removed account.
    let _ = std::fs::remove_file(legacy_path);
    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gmail(email: &str, connection: &str) -> GmailConnection {
        GmailConnection {
            email: String::from(email),
            connection_id: String::from(connection),
            provider: String::from("gmail"),
            status: String::from("active"),
            connected_at: String::new(),
        }
    }

    fn sample() -> Registry {
        let mut registry = Registry::default();
        let first = registry.upsert_today("One@Example.com");
        let second = registry.upsert_today("two@example.com");
        registry.apply_connector_answer(
            &first,
            vec![gmail("a@gmail.com", "conn-a"), gmail("b@gmail.com", "conn-b")],
            Some(5),
            Some(2),
            String::from("2026-12-25T07:00:00+08:00"),
        );
        registry.apply_connector_answer(
            &second,
            vec![gmail("c@gmail.com", "conn-c")],
            Some(5),
            Some(1),
            String::from("2026-12-25T07:01:00+08:00"),
        );
        registry
    }

    #[test]
    fn routing_finds_the_owning_today_account() {
        let registry = sample();
        assert_eq!(registry.owner_of_gmail("b@gmail.com").as_deref(), Some("today-1"));
        assert_eq!(registry.owner_of_gmail("C@GMAIL.COM").as_deref(), Some("today-2"));
        assert_eq!(registry.owner_of_gmail("missing@gmail.com"), None);
        assert_eq!(registry.owner_of_connection("conn-c").as_deref(), Some("today-2"));
        assert_eq!(registry.all_gmail().len(), 3);
    }

    #[test]
    fn reconnecting_the_same_email_reuses_the_entry() {
        let mut registry = sample();
        assert_eq!(registry.upsert_today("one@example.com"), "today-1");
        assert_eq!(registry.accounts.len(), 2);
        assert_eq!(registry.upsert_today("three@example.com"), "today-3");
        // Ids are never reused after a removal, so a stale session file
        // can never be picked up by a different account.
        registry.remove("today-2");
        assert_eq!(registry.upsert_today("four@example.com"), "today-4");
    }

    #[test]
    fn disconnect_updates_the_map_without_a_connector_call() {
        let mut registry = sample();
        assert_eq!(registry.remove_connection("conn-a").as_deref(), Some("today-1"));
        let first = registry.get("today-1").unwrap();
        assert_eq!(first.gmail.len(), 1);
        assert_eq!(first.current_google_accounts, Some(1));
        assert_eq!(registry.owner_of_gmail("a@gmail.com"), None);
        assert_eq!(registry.remove_connection("conn-a"), None);
    }

    #[test]
    fn expired_session_marks_and_clears_per_account() {
        let mut registry = sample();
        assert!(registry.mark_session_expired("today-2", String::from("2026-12-25T08:00:00+08:00")));
        assert!(!registry.get("today-1").unwrap().session_expired);
        let second = registry.get("today-2").unwrap();
        assert!(second.session_expired);
        assert_eq!(second.session_expired_at.as_deref(), Some("2026-12-25T08:00:00+08:00"));
        assert!(second.to_json()["session_expired"].as_bool().unwrap());
        // A fresh login clears only that account.
        assert!(registry.clear_session_expired("today-2"));
        assert!(!registry.get("today-2").unwrap().session_expired);
        assert!(!registry.clear_session_expired("today-2"));
        // A successful connector check also proves the session alive.
        registry.mark_session_expired("today-1", String::from("2026-12-25T08:05:00+08:00"));
        registry.apply_connector_answer("today-1", vec![], Some(5), Some(0), String::from("2026-12-25T08:06:00+08:00"));
        assert!(!registry.get("today-1").unwrap().session_expired);
        assert!(!registry.mark_session_expired("today-99", String::new()));
    }

    #[test]
    fn map_round_trips_through_disk() {
        let dir = std::env::temp_dir().join(format!(
            "todayai-mail-accounts-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("accounts.json");
        let registry = sample();
        registry.save_to(&path).unwrap();
        assert_eq!(Registry::load_from(&path), registry);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"connectionId\": \"conn-a\""));
        assert!(text.contains("last_checked"));
    }

    #[test]
    fn legacy_session_migrates_to_the_first_account() {
        let dir = std::env::temp_dir().join(format!(
            "todayai-mail-migrate-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let accounts_path = dir.join("accounts.json");
        let legacy_path = dir.join("login-state.json");
        let sessions_dir = dir.join("sessions");
        let key_path = dir.join("session.key");
        let stored = StoredSession {
            email: String::from("legacy@example.com"),
            cookie: String::from("cookie-value"),
            device_id: String::from("device-1"),
            uid: String::from("uid-1"),
        };
        crate::today::session::save_session_to(&legacy_path, &key_path, &stored, "the-api-key")
            .unwrap();

        let registry = migrate_legacy_session_from(
            &accounts_path,
            &legacy_path,
            &sessions_dir,
            &key_path,
            "the-api-key",
        );
        assert_eq!(registry.accounts.len(), 1);
        let first = registry.first().unwrap();
        assert_eq!(first.id, "today-1");
        assert_eq!(first.email, "legacy@example.com");
        // Migration never calls the connector, so the Gmail list is
        // unknown until the first refresh.
        assert!(first.gmail.is_empty());
        assert_eq!(first.last_checked, None);
        assert!(!legacy_path.exists());
        let moved = crate::today::session::load_session_from(
            &sessions_dir.join("today-1.json"),
            &key_path,
            "the-api-key",
        )
        .unwrap();
        assert_eq!(moved, stored);
        // Running migration again is a no op.
        let again = migrate_legacy_session_from(
            &accounts_path,
            &legacy_path,
            &sessions_dir,
            &key_path,
            "the-api-key",
        );
        assert_eq!(again.accounts.len(), 1);
    }
}
