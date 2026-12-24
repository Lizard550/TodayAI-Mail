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
    #[serde(default)]
    pub otp: Option<String>,
    #[serde(default)]
    pub urls: Vec<String>,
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
    #[serde(default)]
    pub otp: Option<String>,
    #[serde(default)]
    pub urls: Vec<String>,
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


/// Decode the HTML entities that show up in mail snippets and bodies
/// copied from HTML mail: named basics plus decimal and hex numeric
/// references. Unknown entities are left exactly as written.
fn decode_html_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let decoded = tail
            .find(';')
            .filter(|end| *end <= 10)
            .and_then(|end| {
                let entity = &tail[1..end];
                let ch = match entity {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some(' '),
                    _ => entity
                        .strip_prefix("#x")
                        .or_else(|| entity.strip_prefix("#X"))
                        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                        .or_else(|| {
                            entity
                                .strip_prefix('#')
                                .and_then(|dec| dec.parse::<u32>().ok())
                        })
                        .and_then(char::from_u32),
                };
                ch.map(|ch| (ch, end + 1))
            });
        match decoded {
            Some((ch, used)) => {
                out.push(ch);
                rest = &tail[used..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Normalize a mail date to ISO 8601 when it parses with confidence.
/// Timezone aware input keeps its offset. A naive date and time becomes
/// ISO local time with no offset, since inventing one would be a lie.
/// Anything unrecognized is returned exactly as written.
fn normalize_date(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return String::new();
    }
    if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(text) {
        return parsed.to_rfc3339();
    }
    if let Ok(parsed) = chrono::DateTime::parse_from_rfc2822(text) {
        return parsed.to_rfc3339();
    }
    for format in [
        "%Y-%m-%d %H:%M:%S %:z",
        "%Y-%m-%d %H:%M %:z",
        "%d %b %Y %H:%M:%S %:z",
        "%d %b %Y %H:%M %:z",
        "%a, %d %b %Y %H:%M:%S %:z",
        "%a, %d %b %Y %H:%M %:z",
    ] {
        if let Ok(parsed) = chrono::DateTime::parse_from_str(text, format) {
            return parsed.to_rfc3339();
        }
    }
    for format in [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%d %b %Y %H:%M:%S",
        "%d %b %Y %H:%M",
        "%b %d, %Y, %I:%M %p",
        "%b %d, %Y %I:%M %p",
        "%Y/%m/%d %H:%M:%S",
        "%Y/%m/%d %H:%M",
    ] {
        if let Ok(parsed) = chrono::NaiveDateTime::parse_from_str(text, format) {
            return parsed.format("%Y-%m-%dT%H:%M:%S").to_string();
        }
    }
    text.to_string()
}

fn valid_otp(candidate: &str, subject: &str, body: &str) -> Option<String> {
    let code = candidate.trim();
    let len = code.chars().count();
    if !(4..=12).contains(&len)
        || !code.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        || !code.chars().any(|ch| ch.is_ascii_alphanumeric())
        || code.starts_with('-')
        || code.ends_with('-')
    {
        return None;
    }
    if subject.contains(code) || body.contains(code) {
        Some(code.to_string())
    } else {
        None
    }
}

fn valid_url(candidate: &str, body: &str) -> Option<String> {
    let decoded = decode_html_entities(candidate);
    let url = decoded.trim().trim_end_matches(|ch| matches!(ch, '.' | ',' | ';' | ')' | ']' | '}'));
    if url.is_empty() || !body.contains(url) || url.chars().any(char::is_whitespace) {
        return None;
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = rest
        .split(|ch| matches!(ch, '/' | '?' | '#'))
        .next()
        .unwrap_or_default();
    let host = host.rsplit('@').next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    if host.is_empty()
        || !host.contains('.')
        || host.starts_with('.')
        || host.ends_with('.')
        || !host
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.'))
    {
        return None;
    }
    Some(url.to_string())
}

fn extracted_otp(value: &Value, subject: &str, body: &str) -> Option<String> {
    let candidate = match value.get("otp") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        _ => return None,
    };
    valid_otp(&candidate, subject, body)
}

fn extracted_urls(value: &Value, body: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(list) = value.get("urls").and_then(Value::as_array) {
        for item in list {
            if let Some(text) = item.as_str() {
                if let Some(url) = valid_url(text, body) {
                    if !out.contains(&url) {
                        out.push(url);
                    }
                }
            }
        }
    }
    out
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
        let subject = decode_html_entities(&text_at(item, "subject"));
        let snippet = decode_html_entities(&text_at(item, "snippet"));
        out.push(MailMeta {
            id: text_at(item, "id"),
            from: text_at(item, "from"),
            to: text_at(item, "to"),
            otp: extracted_otp(item, &subject, &snippet),
            urls: extracted_urls(item, &snippet),
            subject,
            date: normalize_date(&text_at(item, "date")),
            snippet,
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
    let subject = decode_html_entities(&text_at(message, "subject"));
    let body_text = decode_html_entities(&text_at(message, "body_text"));
    Ok(MailFull {
        id: text_at(message, "id"),
        from: text_at(message, "from"),
        to: text_at(message, "to"),
        cc: text_at(message, "cc"),
        otp: extracted_otp(message, &subject, &body_text),
        urls: extracted_urls(message, &body_text),
        subject,
        date: normalize_date(&text_at(message, "date")),
        body_text,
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
        assert_eq!(mail.otp, None);
        assert!(mail.urls.is_empty());
    }

    #[test]
    fn numeric_otp_and_urls_are_extracted() {
        let raw = "{\"ok\":true,\"message\":{\"subject\":\"Verify\",\"body_text\":\"Your code is 483920. Open https://example.com/verify?token=abc\",\"otp\":\"483920\",\"urls\":[\"https://example.com/verify?token=abc\"]}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(mail.otp.as_deref(), Some("483920"));
        assert_eq!(mail.urls, vec!["https://example.com/verify?token=abc"]);
    }

    #[test]
    fn alphanumeric_otp_is_extracted() {
        let raw = "{\"ok\":true,\"messages\":[{\"subject\":\"Your AMD code\",\"snippet\":\"Use A7K9-2QX4 to continue\",\"otp\":\"A7K9-2QX4\",\"urls\":[]}]}";
        let messages = parse_list(raw).unwrap();
        assert_eq!(messages[0].otp.as_deref(), Some("A7K9-2QX4"));
    }

    #[test]
    fn invented_otp_and_duplicate_urls_are_rejected() {
        let raw = "{\"ok\":true,\"message\":{\"subject\":\"Hello\",\"body_text\":\"Open https://example.com/a and https://example.com/a\",\"otp\":\"ZZZ999\",\"urls\":[\"https://example.com/a\",\"https://example.com/a\",\"https://invented.example/x\",\"javascript:alert(1)\"]}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(mail.otp, None);
        assert_eq!(mail.urls, vec!["https://example.com/a"]);
    }

    #[test]
    fn no_code_means_null_otp_and_empty_urls() {
        let raw = "{\"ok\":true,\"message\":{\"subject\":\"Promo\",\"body_text\":\"Sale this week\",\"otp\":null,\"urls\":[]}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(mail.otp, None);
        assert!(mail.urls.is_empty());
    }

    #[test]
    fn old_cached_mail_without_extraction_fields_still_parses() {
        let meta: MailMeta = serde_json::from_str(
            "{\"id\":\"x\",\"from\":\"a@example.com\",\"to\":\"b@example.com\",\"subject\":\"hi\",\"date\":\"\",\"snippet\":\"yo\",\"unread\":false}",
        )
        .unwrap();
        assert_eq!(meta.otp, None);
        assert!(meta.urls.is_empty());
        let full: MailFull = serde_json::from_str(
            "{\"id\":\"x\",\"from\":\"a@example.com\",\"to\":\"b@example.com\",\"cc\":\"\",\"subject\":\"hi\",\"date\":\"\",\"body_text\":\"yo\",\"attachments\":[],\"truncated\":false}",
        )
        .unwrap();
        assert_eq!(full.otp, None);
        assert!(full.urls.is_empty());
    }
    #[test]
    fn json_in_markdown_fence_is_extracted() {
        let raw = "Here is the result:\n```json\n{\"ok\":true,\"messages\":[{\"from\":\"a@example.com\",\"subject\":\"hi\"}]}\n```\nLet me know if you need more.";
        let messages = parse_list(raw).unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].subject, "hi");
    }

    #[test]
    fn prose_with_braces_before_json_is_skipped() {
        let raw = "Note {not json} then {\"ok\":true,\"message\":{\"subject\":\"hi\",\"body_text\":\"yo\"}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(mail.subject, "hi");
    }

    #[test]
    fn truncated_json_is_an_error_not_a_panic() {
        let raw = "{\"ok\":true,\"message\":{\"subject\":\"hi\",\"body_text\":\"cut off mid sen";
        assert!(matches!(parse_get(raw), Err(AppError::Json(_))));
        let raw_list = "{\"ok\":true,\"messages\":[{\"from\":\"a@example.com\"";
        assert!(parse_list(raw_list).is_err());
    }

    #[test]
    fn otp_surrounded_by_html_entities_is_found() {
        let raw = "{\"ok\":true,\"message\":{\"subject\":\"Verify&nbsp;now\",\"body_text\":\"Your code&nbsp;is&nbsp;<b>483920</b>&nbsp;today\",\"otp\":\"483920\",\"urls\":[]}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(mail.otp.as_deref(), Some("483920"));
        assert_eq!(mail.subject, "Verify now");
        assert!(mail.body_text.contains("code is <b>483920</b> today"));
    }

    #[test]
    fn otp_split_by_numeric_entity_is_decoded() {
        let raw = "{\"ok\":true,\"message\":{\"subject\":\"Code\",\"body_text\":\"Use 483&#57;20 now\",\"otp\":\"483920\",\"urls\":[]}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(mail.otp.as_deref(), Some("483920"));
    }

    #[test]
    fn url_with_ampersand_entity_matches_decoded_body() {
        let raw = "{\"ok\":true,\"message\":{\"subject\":\"Verify\",\"body_text\":\"Open https://example.com/verify?token=abc&amp;next=home now\",\"otp\":null,\"urls\":[\"https://example.com/verify?token=abc&amp;next=home\"]}}";
        let mail = parse_get(raw).unwrap();
        assert_eq!(
            mail.urls,
            vec!["https://example.com/verify?token=abc&next=home"]
        );
        assert!(mail.body_text.contains("token=abc&next=home"));
    }

    #[test]
    fn dates_normalize_to_iso_when_recognized() {
        assert_eq!(
            normalize_date("Thu, 24 Dec 2026 17:14:00 +0800"),
            "2026-12-24T17:14:00+08:00"
        );
        assert_eq!(
            normalize_date("2026-12-24T17:14:00+08:00"),
            "2026-12-24T17:14:00+08:00"
        );
        assert_eq!(
            normalize_date("24 Dec 2026 17:14 +08:00"),
            "2026-12-24T17:14:00+08:00"
        );
        assert_eq!(
            normalize_date("Dec 24, 2026, 5:14 PM"),
            "2026-12-24T17:14:00"
        );
        assert_eq!(normalize_date("2026-12-24 17:14"), "2026-12-24T17:14:00");
    }

    #[test]
    fn unrecognized_dates_are_kept_as_written() {
        assert_eq!(normalize_date("yesterday evening"), "yesterday evening");
        assert_eq!(normalize_date("24/12/2026"), "24/12/2026");
        assert_eq!(normalize_date(""), "");
        let raw = "{\"ok\":true,\"messages\":[{\"subject\":\"hi\",\"date\":\"Thu, 24 Dec 2026 17:14:00 +0800\",\"snippet\":\"yo\"}]}";
        let messages = parse_list(raw).unwrap();
        assert_eq!(messages[0].date, "2026-12-24T17:14:00+08:00");
    }
}
