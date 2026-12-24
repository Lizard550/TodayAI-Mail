use std::time::{Duration, Instant};

use reqwest::Method;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::support::error::{AppError, AppResult};
use crate::today::client::{unwrap_data, Account, Client};

#[derive(Debug, Clone)]
pub struct Canonical {
    pub id: String,
    pub role: String,
    pub state: String,
    pub is_final: bool,
    pub client_message_id: String,
    pub origin_client_message_id: String,
    pub reply_to: String,
    pub created_at: i64,
    pub text: String,
}

impl Canonical {
    pub fn is_complete(&self) -> bool {
        if self.is_final {
            return true;
        }
        let state = self.state.to_lowercase();
        state.contains("complete")
            || state.contains("interrupt")
            || state.contains("fail")
            || state == "done"
    }
}

impl Canonical {
    pub fn from_value(value: &Value) -> Canonical {
        let mut parts = Vec::new();
        for pointer in ["/body/parts", "/parts", "/body/content", "/content"] {
            if let Some(list) = value.pointer(pointer).and_then(Value::as_array) {
                for part in list {
                    if let Some(text) = part.as_str() {
                        if !text.is_empty() {
                            parts.push(text.to_string());
                        }
                        continue;
                    }
                    let kind = part
                        .get("messageType")
                        .or_else(|| part.get("type"))
                        .and_then(Value::as_str)
                        .unwrap_or("text")
                        .to_lowercase();
                    let mut text = String::new();
                    for key in ["text", "content", "value", "markdown"] {
                        if let Some(found) = part.get(key).and_then(Value::as_str) {
                            text = found.to_string();
                            break;
                        }
                        if let Some(found) = part
                            .pointer(&format!("/{}/text", key))
                            .and_then(Value::as_str)
                        {
                            text = found.to_string();
                            break;
                        }
                    }
                    if text.is_empty() {
                        continue;
                    }
                    if kind.contains("reason") || kind.contains("think") {
                        continue;
                    }
                    parts.push(text);
                }
            }
        }
        if parts.is_empty() {
            for pointer in ["/body/text", "/body/markdown", "/text", "/markdown"] {
                if let Some(text) = value.pointer(pointer).and_then(Value::as_str) {
                    if !text.is_empty() {
                        parts.push(text.to_string());
                        break;
                    }
                }
            }
        }
        Canonical {
            id: string_at(value, "id"),
            role: string_at(value, "role"),
            state: string_at(value, "state"),
            is_final: value
                .get("isFinal")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            client_message_id: string_at(value, "clientMessageId"),
            origin_client_message_id: pick(
                value,
                &[
                    "originClientMessageId",
                    "clientMessageId",
                    "replyToClientMessageId",
                ],
            ),
            reply_to: pick(value, &["replyTo", "replyToMessageId", "parentMessageId"]),
            created_at: stamp(value),
            text: parts.join(""),
        }
    }
}

fn string_at(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn pick(value: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(found) = value.get(*key).and_then(Value::as_str) {
            if !found.is_empty() {
                return found.to_string();
            }
        }
    }
    String::new()
}

fn stamp(value: &Value) -> i64 {
    for key in ["createdAt", "updatedAt", "timestamp"] {
        if let Some(number) = value.get(key).and_then(Value::as_i64) {
            return number;
        }
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            if let Ok(parsed) = text.parse::<i64>() {
                return parsed;
            }
        }
    }
    0
}

pub struct Turn {
    pub conversation_id: String,
    pub client_message_id: String,
    pub user_message_id: String,
    pub initial: Option<Canonical>,
}

impl Client {
    pub async fn send_prompt(&self, account: &Account, prompt: &str) -> AppResult<Turn> {
        let client_message_id = Uuid::new_v4().to_string();
        let part_id = Uuid::new_v4().to_string();
        let parts = json!([{ "id": part_id, "type": "text", "text": prompt }]);
        let fresh_body = json!({
            "body": { "parts": parts },
            "clientMessageId": client_message_id,
            "isMainChat": true,
            "conversationId": "main"
        });
        let mut result = self
            .api(account, Method::POST, "/v1/messages", &[], Some(fresh_body))
            .await?;
        if result.0 >= 400 {
            let retry_part = Uuid::new_v4().to_string();
            let retry_parts = json!([{ "id": retry_part, "type": "text", "text": prompt }]);
            let main_body = json!({
                "body": { "parts": retry_parts },
                "clientMessageId": client_message_id,
                "isMainChat": true
            });
            result = self
                .api(account, Method::POST, "/v1/messages", &[], Some(main_body))
                .await?;
        }
        let (status, value) = result;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today chat api answered status {}",
                status
            )));
        }
        let data = unwrap_data(&value);
        let mut turn = Turn {
            conversation_id: pick(&data, &["conversationId", "conversation_id", "threadId"]),
            client_message_id: client_message_id.clone(),
            user_message_id: pick(&data, &["messageId"]),
            initial: None,
        };
        if let Some(message) = data.get("canonicalMessage") {
            let parsed = Canonical::from_value(message);
            if !parsed.id.is_empty() {
                turn.user_message_id = parsed.id.clone();
            }
            let inner = pick(message, &["conversationId"]);
            if !inner.is_empty() && inner != "main" {
                turn.conversation_id = inner;
            }
            turn.initial = Some(parsed);
        }
        if turn.conversation_id.is_empty() {
            turn.conversation_id = String::from("main");
        }
        Ok(turn)
    }

    pub async fn history(
        &self,
        account: &Account,
        conversation_id: &str,
        limit: usize,
    ) -> AppResult<Vec<Canonical>> {
        let (status, value) = self
            .api(
                account,
                Method::GET,
                "/v1/conversations/messages",
                &[
                    ("conversationId", conversation_id.to_string()),
                    ("limit", limit.to_string()),
                ],
                None,
            )
            .await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today history api answered status {}",
                status
            )));
        }
        let data = unwrap_data(&value);
        let list = data
            .get("items")
            .and_then(Value::as_array)
            .or_else(|| data.get("messages").and_then(Value::as_array))
            .or_else(|| value.get("items").and_then(Value::as_array))
            .or_else(|| value.get("messages").and_then(Value::as_array))
            .or_else(|| data.as_array())
            .or_else(|| value.as_array());
        let mut out = Vec::new();
        if let Some(items) = list {
            for item in items {
                out.push(Canonical::from_value(item));
            }
        }
        Ok(out)
    }

    pub async fn ask(&self, account: &Account, prompt: &str) -> AppResult<String> {
        let turn = self.send_prompt(account, prompt).await?;
        let interval = Duration::from_millis(self.cfg.today.poll_interval_ms.max(200));
        let deadline = Instant::now() + Duration::from_secs(self.cfg.today.poll_timeout_seconds);
        let mut last = String::new();
        let mut quiet = Instant::now();
        if let Some(seed) = &turn.initial {
            let text = seed.text.clone();
            if !text.trim().is_empty()
                && is_assistant(&seed.role)
                && !same_text(&text, prompt)
                && seed.is_complete()
            {
                last = text;
            }
        }
        loop {
            if Instant::now() >= deadline {
                break;
            }
            match self.history(account, &turn.conversation_id, 24).await {
                Ok(items) => {
                    let pieces = answers(&items, &turn);
                    if !pieces.is_empty() {
                        let mut text = String::new();
                        for piece in &pieces {
                            let part = piece.text.trim().to_string();
                            if part.is_empty() {
                                continue;
                            }
                            if !text.is_empty() {
                                text.push_str("\n\n");
                            }
                            text.push_str(&part);
                        }
                        if !text.is_empty() && same_text(&text, prompt) {
                            tokio::time::sleep(interval).await;
                            continue;
                        }
                        let changed = text != last;
                        let closed = pieces.iter().any(|piece| piece.is_complete());
                        stable_state(&mut last, text, changed, &mut quiet);
                        if closed && !last.is_empty() && quiet.elapsed() >= Duration::from_millis(2000) {
                            return Ok(last);
                        }
                    }
                }
                Err(err) => {
                    if last.is_empty() && Instant::now() + interval >= deadline {
                        return Err(err);
                    }
                }
            }
            tokio::time::sleep(interval).await;
        }
        if last.is_empty() {
            Err(AppError::upstream(String::from(
                "the Today reply did not arrive before the timeout",
            )))
        } else {
            Ok(last)
        }
    }
}

fn stable_state(last: &mut String, text: String, changed: bool, quiet: &mut Instant) {
    if changed {
        *last = text;
        *quiet = Instant::now();
    }
}

fn same_text(left: &str, right: &str) -> bool {
    left.trim() == right.trim()
}

fn is_assistant(role: &str) -> bool {
    let value = role.to_lowercase();
    value.contains("assist") || value.contains("model") || value == "ai"
}

fn answers(items: &[Canonical], turn: &Turn) -> Vec<Canonical> {
    if items.is_empty() {
        return Vec::new();
    }
    let total = items.len();
    let newest = items[0].created_at;
    let oldest = items[total - 1].created_at;
    let descending = newest > 0 && oldest > 0 && newest > oldest;
    let step = |index: usize| -> usize {
        if descending {
            total - 1 - index
        } else {
            index
        }
    };
    let owns = |item: &Canonical| {
        (!item.origin_client_message_id.is_empty()
            && item.origin_client_message_id == turn.client_message_id)
            || (!item.client_message_id.is_empty()
                && item.client_message_id == turn.client_message_id)
            || (!turn.user_message_id.is_empty()
                && item.reply_to == turn.user_message_id)
    };
    let anchor = items.iter().position(|item| {
        (!item.client_message_id.is_empty() && item.client_message_id == turn.client_message_id)
            || (!turn.user_message_id.is_empty() && item.id == turn.user_message_id)
    });
    let anchor_step = anchor.map(step);
    let mut picked: Vec<(i64, usize, Canonical)> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if !is_assistant(&item.role) || item.text.trim().is_empty() {
            continue;
        }
        let owned = owns(item);
        let after_anchor = match anchor_step {
            Some(value) => step(index) > value,
            None => true,
        };
        if !owned && !after_anchor {
            continue;
        }
        if owned || after_anchor {
            picked.push((item.created_at, step(index), item.clone()));
        }
    }
    picked.sort_by(|a, b| (a.1).cmp(&b.1));
    picked.into_iter().map(|(_, _, item)| item).collect()
}

