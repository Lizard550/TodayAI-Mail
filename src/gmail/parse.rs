use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MailMeta {
    pub id: String,
    pub from: String,
    pub to: String,
    pub subject: String,
    pub date: String,
    pub snippet: String,
    pub unread: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MailFull {
    pub id: String,
    pub from: String,
    pub to: String,
    pub cc: String,
    pub subject: String,
    pub date: String,
    pub body_text: String,
    pub attachments: Vec<String>,
    pub truncated: bool,
}

pub fn extract_json(text: &str) -> Option<Value> {
    let mut search = text;
    while let Some(start) = search.find('{') {
        let sub = &search[start..];
        if let Some(length) = balanced_object(sub) {
            if let Ok(value) = serde_json::from_str::<Value>(&sub[..length]) {
                if value.is_object() {
                    return Some(value);
                }
            }
        }
        search = &search[start + 1..];
    }
    None
}

fn balanced_object(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escape = false;
    for (index, ch) in text.char_indices() {
        if in_string {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(index + ch.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

fn text_at(value: &Value, key: &str) -> String {
    match value.get(key) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::Bool(flag)) => flag.to_string(),
        _ => String::new(),
    }
}

pub fn parse_list(raw: &str) -> AppResult<Vec<MailMeta>> {
    let value = extract_json(raw)
        .ok_or_else(|| AppError::json(String::from("the Today reply carried no json object")))?;
    if value.get("ok").and_then(Value::as_bool) == Some(false) {
        let reason = text_at(&value, "error");
        return Err(AppError::upstream(if reason.is_empty() {
            String::from("the Today list request failed")
        } else {
            reason
        }));
    }
    let items = value
        .get("messages")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::json(String::from("the Today reply carried no messages array")))?;
    let mut out = Vec::new();
    for item in items {
        if !item.is_object() {
            continue;
        }
        out.push(MailMeta {
            id: text_at(item, "id"),
            from: text_at(item, "from"),
            to: text_at(item, "to"),
            subject: text_at(item, "subject"),
            date: text_at(item, "date"),
            snippet: text_at(item, "snippet"),
            unread: item.get("unread").and_then(Value::as_bool).unwrap_or(false),
        });
    }
    Ok(out)
}

pub fn parse_accounts(raw: &str) -> AppResult<Vec<String>> {
    let value = extract_json(raw)
        .ok_or_else(|| AppError::json(String::from("the Today reply carried no json object")))?;
    let list = value
        .get("gmail_accounts")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            AppError::json(String::from("the Today reply carried no gmail_accounts array"))
        })?;
    let mut out = Vec::new();
    for item in list {
        if let Some(text) = item.as_str() {
            let clean = text.trim();
            if !clean.is_empty() {
                out.push(clean.to_string());
            }
        }
    }
    Ok(out)
}

pub fn parse_get(raw: &str) -> AppResult<MailFull> {
    let value = extract_json(raw)
        .ok_or_else(|| AppError::json(String::from("the Today reply carried no json object")))?;
    if value.get("ok").and_then(Value::as_bool) == Some(false) {
        let reason = text_at(&value, "error");
        if reason == "not_found" {
            return Err(AppError::not_found(String::from(
                "the requested email was not found",
            )));
        }
        return Err(AppError::upstream(if reason.is_empty() {
            String::from("the Today get request failed")
        } else {
            reason
        }));
    }
    let message = value
        .get("message")
        .filter(|item| item.is_object())
        .ok_or_else(|| AppError::json(String::from("the Today reply carried no message object")))?;
    let mut attachments = Vec::new();
    if let Some(list) = message.get("attachments").and_then(Value::as_array) {
        for item in list {
            match item {
                Value::String(text) => attachments.push(text.clone()),
                Value::Object(_) => {
                    let name = text_at(item, "filename");
                    if !name.is_empty() {
                        attachments.push(name);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(MailFull {
        id: text_at(message, "id"),
        from: text_at(message, "from"),
        to: text_at(message, "to"),
        cc: text_at(message, "cc"),
        subject: text_at(message, "subject"),
        date: text_at(message, "date"),
        body_text: text_at(message, "body_text"),
        attachments,
        truncated: message
            .get("truncated")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_inside_prose_is_extracted() {
        let raw = "Sure thing\n{\"ok\":true,\"messages\":[{\"from\":\"a@example.com\",\"subject\":\"hello\"}]}\nend";
        let value = extract_json(raw).unwrap();
        assert_eq!(value["ok"], true);
    }

    #[test]
    fn a_list_reply_is_read() {
        let raw = "{\"ok\":true,\"messages\":[{\"id\":\"x\",\"from\":\"a@example.com\",\"to\":\"b@example.com\",\"subject\":\"hi\",\"snippet\":\"yo\",\"unread\":true}]}";
        let messages = parse_list(raw).unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].from, "a@example.com");
        assert!(messages[0].unread);
    }

    #[test]
    fn a_missing_message_is_not_found() {
        let raw = "{\"ok\":false,\"error\":\"not_found\"}";
        assert!(matches!(parse_get(raw), Err(AppError::NotFound(_))));
    }

    #[test]
    fn a_full_message_is_read() {
        let raw = "{\"ok\":true,\"message\":{\"from\":\"a@example.com\",\"to\":\"me@example.com\",\"subject\":\"code\",\"body_text\":\"line one\\nline two\",\"attachments\":[{\"filename\":\"a.pdf\"}],\"truncated\":false}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(mail.body_text, "line one\nline two");
        assert_eq!(mail.attachments, vec!["a.pdf".to_string()]);
    }
}
