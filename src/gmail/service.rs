use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use serde_json::{json, Value};

use crate::config::Config;
use crate::gmail::cache::Cache;
use crate::gmail::parse::{parse_get, parse_list, MailFull, MailMeta};
use crate::gmail::prompt::{
    get_prompt, inbox_prompt, repair_prompt, GetQuery, ListQuery,
};
use crate::support::error::{AppError, AppResult};
use crate::today::client::{stable_key, Account, Client};
use crate::today::session::{load_session, StoredSession};

#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<Config>,
    pub client: Arc<Client>,
    pub session: Arc<RwLock<Option<StoredSession>>>,
    pub account: Arc<RwLock<Option<Arc<Account>>>>,
    pub cache: Arc<Mutex<Cache>>,
    pub index: Arc<Mutex<HashMap<String, GetQuery>>>,
    pub logs: Arc<Mutex<Vec<Value>>>,
    pub model: Arc<RwLock<String>>,
}

impl AppState {
    pub async fn direct_accounts(&self) -> AppResult<Value> {
        self.direct_accounts_json().await
    }

    pub fn build(cfg: Config, client: Client) -> AppState {
        let stored = load_session(&cfg.server.api_key);
        let account = stored
            .as_ref()
            .map(|item| Arc::new(Account::from_session(item)));
        let mut index = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(crate::support::consts::INDEX_FILE) {
            if let Ok(parsed) = serde_json::from_str::<HashMap<String, GetQuery>>(&text) {
                index = parsed;
            }
        }
        AppState {
            cfg: Arc::new(cfg),
            client: Arc::new(client),
            session: Arc::new(RwLock::new(stored)),
            account: Arc::new(RwLock::new(account)),
            cache: Arc::new(Mutex::new(Cache::new())),
            index: Arc::new(Mutex::new(index)),
            logs: Arc::new(Mutex::new(Vec::new())),
            model: Arc::new(RwLock::new(load_model())),
        }
    }

    pub fn current_model(&self) -> String {
        self.model.read().unwrap().clone()
    }

    pub async fn set_model(&self, model: &str) -> AppResult<String> {
        let trimmed = model.trim();
        if trimmed.is_empty() {
            return Err(AppError::config(String::from("the model name is empty")));
        }
        let account = self.current()?;
        let selected = self.client.select_model(&account, trimmed).await?;
        *self.model.write().unwrap() = selected.clone();
        save_model(&selected);
        Ok(selected)
    }

    pub fn current(&self) -> AppResult<Arc<Account>> {
        let guard = self.account.read().unwrap();
        guard
            .as_ref()
            .cloned()
            .ok_or_else(|| AppError::auth(String::from("no Today account is connected")))
    }

    pub fn connected_email(&self) -> Option<String> {
        self.session
            .read()
            .unwrap()
            .as_ref()
            .map(|item| item.email.clone())
    }

    pub fn install_session(&self, stored: StoredSession) {
        let account = Arc::new(Account::from_session(&stored));
        *self.account.write().unwrap() = Some(account);
        *self.session.write().unwrap() = Some(stored);
    }

    pub fn logout(&self) {
        *self.account.write().unwrap() = None;
        *self.session.write().unwrap() = None;
        crate::today::session::clear_session();
        self.cache.lock().unwrap().clear();
    }

    fn save_index(&self) {
        let mut guard = self.index.lock().unwrap();
        if guard.len() > 400 {
            let mut keys: Vec<String> = guard.keys().cloned().collect();
            keys.sort();
            let keep: std::collections::HashSet<String> = keys[keys.len() - 400..]
                .iter()
                .cloned()
                .collect();
            guard.retain(|key, _| keep.contains(key));
        }
        if let Ok(text) = serde_json::to_string_pretty(&*guard) {
            let path = std::path::Path::new(crate::support::consts::INDEX_FILE);
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, text);
        }
    }

    fn connector_data(value: &Value) -> Value {
        value.get("data").cloned().unwrap_or(value.clone())
    }

    pub async fn direct_connect_start(&self) -> AppResult<Value> {
        let account = self.current()?;
        let (status, value) = self.client.oauth_start(&account).await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today connector oauth answered status {}",
                status
            )));
        }
        let data = Self::connector_data(&value);
        Ok(json!({
            "ok": true,
            "authorization_url": data.get("authorizationUrl").and_then(Value::as_str).unwrap_or(""),
            "state": data.get("state").and_then(Value::as_str).unwrap_or(""),
            "expires_in_seconds": 1800,
        }))
    }

    pub async fn direct_connect_status(&self, state: &str) -> AppResult<Value> {
        let account = self.current()?;
        let (status, value) = self.client.oauth_status(&account, state).await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today connector oauth status answered {} with {}",
                status,
                value.get("_raw")
                    .and_then(Value::as_str)
                    .unwrap_or(&value.to_string())
            )));
        }
        let data = Self::connector_data(&value);
        let connection = data.get("connection").cloned().unwrap_or(Value::Null);
        let error = data.get("error").cloned().unwrap_or(Value::Null);
        let done = !matches!(
            data.get("status").and_then(Value::as_str).unwrap_or("pending"),
            "pending" | "processing" | "in_progress" | "waiting" | ""
        );
        Ok(json!({
            "ok": true,
            "status": data.get("status").and_then(Value::as_str).unwrap_or("pending"),
            "done": done,
            "email": connection
                .get("providerAccountLabel")
                .and_then(Value::as_str)
                .unwrap_or(""),
            "error_code": error.get("code").and_then(Value::as_str).unwrap_or(""),
            "error_message": error.get("message").and_then(Value::as_str).unwrap_or(""),
        }))
    }

    pub async fn direct_disconnect(&self, connection_id: &str) -> AppResult<Value> {
        let account = self.current()?;
        let (status, value) = self
            .client
            .gmail_disconnect(&account, connection_id)
            .await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today connector disconnect answered status {}",
                status
            )));
        }
        let _ = value;
        Ok(json!({ "ok": true }))
    }

    pub async fn direct_accounts_json(&self) -> AppResult<Value> {
        let account = self.current()?;
        let (status, value) = self.client.connector_accounts(&account).await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today connector api answered status {}",
                status
            )));
        }
        let data = value.get("data").cloned().unwrap_or(Value::Null);
        let mut emails: Vec<String> = Vec::new();
        let mut connections: Vec<Value> = Vec::new();
        if let Some(items) = data.get("items").and_then(Value::as_array) {
            for item in items {
                let label = item
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if !label.is_empty() {
                    emails.push(label.clone());
                }
                connections.push(json!({
                    "email": label,
                    "connectionId": item.get("connectionId").and_then(Value::as_str).unwrap_or(""),
                    "provider": item.get("provider").and_then(Value::as_str).unwrap_or(""),
                    "status": item.get("status").and_then(Value::as_str).unwrap_or(""),
                    "connectedAt": item.get("connectedAt").and_then(Value::as_str).unwrap_or(""),
                }));
            }
        }
        let limits = json!({
            "max_google_accounts": data
                .pointer("/limits/maxGoogleAccounts")
                .cloned()
                .unwrap_or(Value::Null),
            "current_google_accounts": data
                .pointer("/limits/currentGoogleAccounts")
                .cloned()
                .unwrap_or(Value::Null),
        });
        Ok(json!({
            "ok": true,
            "gmail_accounts": emails,
            "limits": limits,
            "connections": connections,
        }))
    }

    pub async fn list_json(&self, body: Value) -> AppResult<Value> {
        let raw: ListQuery = serde_json::from_value(body)
            .map_err(|err| AppError::json(format!("the list request is not valid: {}", err)))?;
        let query = raw.normalized();
        if query.from.is_none() && query.to.is_none() {
            return self.direct_accounts_json().await;
        }
        let account = self.current()?;
        let key = format!("list:{}", query.cache_key());
        if query.fresh != Some(true) {
            if let Some(hit) = self.cache.lock().unwrap().get(&key) {
                return Ok(hit);
            }
        }
        self.client
            .ensure_selected(&account, &self.current_model())
            .await?;
        let prompt = inbox_prompt(&query);
        let first = self.client.ask(&account, &prompt).await?;
        let parsed = parse_list(&first);
        let mut messages: Vec<MailMeta> = parsed?;
        for message in messages.iter_mut() {
            if message.id.trim().is_empty() {
                message.id = stable_key(&[
                    message.from.as_str(),
                    message.to.as_str(),
                    message.subject.as_str(),
                    message.date.as_str(),
                    message.snippet.as_str(),
                ]);
            }
            let entry = GetQuery {
                id: Some(message.id.clone()),
                from: Some(message.from.clone()).filter(|item| !item.is_empty()),
                to: Some(message.to.clone()).filter(|item| !item.is_empty()),
                subject: Some(message.subject.clone()).filter(|item| !item.is_empty()),
                date: Some(message.date.clone()).filter(|item| !item.is_empty()),
                fresh: None,
            };
            self.index.lock().unwrap().insert(message.id.clone(), entry);
        }
        self.save_index();
        let out = json!({ "ok": true, "messages": messages });
        self.cache
            .lock()
            .unwrap()
            .put(key, out.clone(), self.cfg.mail.list_cache_seconds);
        Ok(out)
    }

    pub async fn get_json(&self, body: Value) -> AppResult<Value> {
        let account = self.current()?;
        let raw: GetQuery = serde_json::from_value(body)
            .map_err(|err| AppError::json(format!("the get request is not valid: {}", err)))?;
        if !raw.has_locator() {
            return Err(AppError::config(String::from(
                "the get request carries no email locator",
            )));
        }
        let resolved = match raw
            .id
            .as_ref()
            .and_then(|id| self.index.lock().unwrap().get(id).cloned())
        {
            Some(found) => found,
            None => raw.clone(),
        };
        if !resolved.has_locator() {
            return Err(AppError::not_found(String::from(
                "no indexed email matched the given id",
            )));
        }
        let key = format!("get:{}", resolved.cache_key());
        if raw.fresh != Some(true) {
            if let Some(hit) = self.cache.lock().unwrap().get(&key) {
                return Ok(hit);
            }
        }
        self.client
            .ensure_selected(&account, &self.current_model())
            .await?;
        let prompt = get_prompt(&resolved);
        let first = self.client.ask(&account, &prompt).await?;
        let mut parsed = parse_get(&first);
        if let Err(AppError::Json(_)) = parsed {
            let second = self
                .client
                .ask(&account, &repair_prompt(&prompt, &first))
                .await?;
            parsed = parse_get(&second);
        }
        let mut message: MailFull = parsed?;
        if message.id.trim().is_empty() {
            message.id = resolved.id.clone().unwrap_or_default();
        }
        let out = json!({ "ok": true, "message": message });
        self.cache
            .lock()
            .unwrap()
            .put(key, out.clone(), self.cfg.mail.detail_cache_seconds);
        Ok(out)
    }

    pub fn record(&self, method: &str, path: &str, status: u16, ms: u128, note: &str) {
        let entry = json!({
            "time": chrono::Local::now().format("%d-%m-%Y %H:%M:%S").to_string(),
            "method": method,
            "path": path,
            "status": status,
            "ms": ms,
            "note": note
        });
        {
            let mut guard = self.logs.lock().unwrap();
            guard.push(entry.clone());
            if guard.len() > 500 {
                let drop_count = guard.len() - 500;
                guard.drain(0..drop_count);
            }
        }
        let color = if status < 400 {
            crate::support::log::G
        } else if status < 500 {
            crate::support::log::Y
        } else {
            crate::support::log::R
        };
        println!(
            "{}{} {} answered {} in {} ms{}",
            color, method, path, status, ms, crate::support::log::RESET
        );
        println!("{}{}{}", color, note, crate::support::log::RESET);
        let line = format!("{}\n", entry);
        let path = std::path::Path::new("database/requests.jsonl");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            use std::io::Write;
            let _ = file.write_all(line.as_bytes());
        }
    }

    pub fn logs_json(&self, limit: usize) -> Vec<Value> {
        let guard = self.logs.lock().unwrap();
        let skip = guard.len().saturating_sub(limit.max(1));
        guard[skip..].iter().rev().cloned().collect()
    }

    pub fn clear_logs(&self) {
        self.logs.lock().unwrap().clear();
        let _ = std::fs::remove_file("database/requests.jsonl");
    }
}

fn load_model() -> String {
    std::fs::read_to_string("database/model.json")
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| {
            value
                .get("model")
                .and_then(Value::as_str)
                .map(|item| item.to_string())
        })
        .filter(|item| !item.trim().is_empty())
        .unwrap_or_default()
}

fn save_model(model: &str) {
    let path = std::path::Path::new("database/model.json");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, json!({ "model": model }).to_string());
}
