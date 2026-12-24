use std::sync::Mutex;
use std::time::{Duration, Instant};

use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, AUTHORIZATION, CONTENT_TYPE, COOKIE, ORIGIN,
    USER_AGENT,
};
use reqwest::{Client as Http, Method, StatusCode};
use serde_json::{json, Value};

use crate::config::Config;
use crate::support::error::{AppError, AppResult};

pub struct Account {
    pub cookie: String,
    pub device_id: String,
    pub uid: String,
    token: Mutex<Option<(String, Instant)>>,
}

impl Account {
    pub fn new(cookie: String, device_id: String, uid: String) -> Account {
        Account {
            cookie,
            device_id,
            uid,
            token: Mutex::new(None),
        }
    }

    pub fn from_session(stored: &crate::today::session::StoredSession) -> Account {
        Account::new(
            stored.cookie.clone(),
            stored.device_id.clone(),
            stored.uid.clone(),
        )
    }

    fn cached_token(&self) -> Option<String> {
        let guard = self.token.lock().unwrap();
        guard
            .as_ref()
            .filter(|(_, expires)| Instant::now() < *expires)
            .map(|(value, _)| value.clone())
    }

    fn store_token(&self, token: String, expires: Instant) {
        *self.token.lock().unwrap() = Some((token, expires));
    }

    fn clear_token(&self) {
        *self.token.lock().unwrap() = None;
    }
}

pub struct Client {
    pub cfg: Config,
    http: Http,
}

impl Client {
    pub fn new(cfg: Config) -> AppResult<Client> {
        let mut builder = Http::builder().timeout(Duration::from_secs(90));
        if let Some(proxy) = crate::net::proxy::load() {
            let built = reqwest::Proxy::all(&proxy).map_err(|err| {
                AppError::config(format!("the proxy could not be built: {}", err))
            })?;
            builder = builder.proxy(built);
            crate::support::log::ly(&format!(
                "Using proxy {}",
                crate::net::proxy::masked(&proxy)
            ));
        }
        let http = builder.build().map_err(|err| {
            AppError::http(format!("the http client could not be built: {}", err))
        })?;
        Ok(Client { cfg, http })
    }

    fn base_headers(&self, json_body: bool) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US"));
        if json_body {
            headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        }
        headers
    }

    fn app_headers(&self, account: &Account, headers: &mut HeaderMap) {
        if let Ok(value) = HeaderValue::from_str(&self.cfg.today.app_version) {
            headers.insert("X-App-Version", value);
        }
        headers.insert("X-Client-Platform", HeaderValue::from_static("android"));
        if let Ok(value) = HeaderValue::from_str(&account.device_id) {
            headers.insert("X-Device-Id", value);
        }
        headers.insert("X-Timezone", HeaderValue::from_static("Asia/Shanghai"));
        if let Ok(value) = HeaderValue::from_str(&self.cfg.user_agent()) {
            headers.insert(USER_AGENT, value);
        }
        if let Ok(value) = HeaderValue::from_str(&self.cfg.today.web_origin) {
            headers.insert(ORIGIN, value);
        }
    }

    pub async fn token(&self, account: &Account) -> AppResult<String> {
        if let Some(token) = account.cached_token() {
            return Ok(token);
        }
        let body = json!({ "audience": self.cfg.today.token_audience, "expiresIn": 3600 });
        let mut last = String::from("the token endpoint was not reached");
        for endpoint in [
            format!("{}/api/token", self.cfg.today.web_origin),
            format!("{}/api/token", self.cfg.today.token_audience),
        ] {
            let mut headers = self.base_headers(true);
            self.app_headers(account, &mut headers);
            if let Ok(value) = HeaderValue::from_str(&account.cookie) {
                headers.insert(COOKIE, value);
            }
            let response = self
                .http
                .post(&endpoint)
                .headers(headers)
                .json(&body)
                .send()
                .await;
            let response = match response {
                Ok(found) => found,
                Err(err) => {
                    last = format!("the token endpoint refused the connection: {}", err);
                    continue;
                }
            };
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if status == StatusCode::NOT_FOUND {
                last = String::from("no token endpoint answered");
                continue;
            }
            if !status.is_success() {
                if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
                    return Err(AppError::auth(format!(
                        "the token endpoint rejected the session cookie with status {}",
                        status.as_u16()
                    )));
                }
                last = format!("the token endpoint answered status {}", status.as_u16());
                continue;
            }
            let parsed: Value = serde_json::from_str(&text).map_err(|err| {
                AppError::json(format!("the token response was not valid json: {}", err))
            })?;
            let token = parsed
                .get("token")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if token.is_empty() {
                last = String::from("the token response carried no token field");
                continue;
            }
            account.store_token(token.clone(), Instant::now() + Duration::from_secs(3000));
            return Ok(token);
        }
        Err(AppError::auth(last))
    }

    pub async fn api(
        &self,
        account: &Account,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<Value>,
    ) -> AppResult<(u16, Value)> {
        let mut refreshed = false;
        loop {
            let token = self.token(account).await?;
            let mut url = format!("{}{}", self.cfg.today.api_origin, path);
            if !query.is_empty() {
                let pairs: Vec<String> = query
                    .iter()
                    .map(|(key, value)| {
                        format!(
                            "{}={}",
                            urlencoding::encode(key),
                            urlencoding::encode(value)
                        )
                    })
                    .collect();
                url = format!("{}?{}", url, pairs.join("&"));
            }
            let mut headers = self.base_headers(body.is_some());
            self.app_headers(account, &mut headers);
            if let Ok(value) = HeaderValue::from_str(&format!("Bearer {}", token)) {
                headers.insert(AUTHORIZATION, value);
            }
            if !account.uid.is_empty() {
                if let Ok(value) = HeaderValue::from_str(&account.uid) {
                    headers.insert("X-User-Id", value);
                }
            }
            let mut request = self.http.request(method.clone(), &url).headers(headers);
            if let Some(payload) = &body {
                request = request.json(payload);
            }
            let response = request.send().await.map_err(|err| {
                AppError::http(format!("the api call to {} failed: {}", path, err))
            })?;
            let status = response.status().as_u16();
            let text = response.text().await.unwrap_or_default();
            if status == 401 && !refreshed {
                refreshed = true;
                account.clear_token();
                continue;
            }
            let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            return Ok((status, value));
        }
    }

    pub async fn get(
        &self,
        account: &Account,
        path: &str,
        query: &[(&str, String)],
    ) -> AppResult<Value> {
        let (status, value) = self.api(account, Method::GET, path, query, None).await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today api answered status {}",
                status
            )));
        }
        Ok(unwrap_data(&value))
    }

    pub async fn resolve_uid(&self, account: &Account) -> AppResult<String> {
        let data = self.get(account, "/v1/users/me", &[]).await?;
        let user = data.get("user").unwrap_or(&data);
        let uid = user
            .get("id")
            .or_else(|| user.get("userId"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if uid.is_empty() {
            return Err(AppError::auth(String::from(
                "the profile answer carried no user id",
            )));
        }
        Ok(uid.to_string())
    }
}

pub fn unwrap_data(value: &Value) -> Value {
    value.get("data").cloned().unwrap_or_else(|| value.clone())
}

pub fn stable_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn device_id(cookie: &str) -> String {
    let digest = stable_hash(cookie.as_bytes());
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (digest >> 32) as u32,
        (digest >> 16) as u16,
        digest as u16,
        (digest >> 48) as u16,
        digest & 0xffff_ffff_ffff
    )
}

pub fn stable_key(parts: &[&str]) -> String {
    let joined = parts.join("|");
    format!("m_{:016x}", stable_hash(joined.as_bytes()))
}
