use reqwest::Method;
use serde_json::{json, Value};

use crate::support::error::{AppError, AppResult};
use crate::today::client::{unwrap_data, Account, Client};

pub fn option_key(name: &str) -> String {
    let mut key = name.trim().to_lowercase();
    for prefix in ["today-", "model.", "mode."] {
        if let Some(rest) = key.strip_prefix(prefix) {
            key = rest.to_string();
            break;
        }
    }
    key
}

impl Client {
    pub async fn models(&self, account: &Account) -> AppResult<Vec<String>> {
        if let Ok(options) = self.catalog_options(account).await {
            if !options.is_empty() {
                return Ok(options);
            }
        }
        let (status, value) = self
            .api(account, Method::GET, "/v1/llm/models", &[], None)
            .await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today models api answered status {}",
                status
            )));
        }
        let data = unwrap_data(&value);
        let list = data
            .get("models")
            .and_then(Value::as_array)
            .or_else(|| value.get("models").and_then(Value::as_array));
        let mut out = Vec::new();
        if let Some(items) = list {
            for item in items {
                let disabled = item
                    .get("disabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if disabled {
                    continue;
                }
                let id = item
                    .get("modelId")
                    .or_else(|| item.get("id"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if !id.is_empty() {
                    out.push(id.to_string());
                }
            }
        }
        Ok(out)
    }

    pub async fn catalog_options(&self, account: &Account) -> AppResult<Vec<String>> {
        let (status, value) = self
            .api(
                account,
                Method::GET,
                "/v1/model-services/catalog",
                &[],
                None,
            )
            .await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today catalog api answered status {}",
                status
            )));
        }
        let data = unwrap_data(&value);
        let mut out = Vec::new();
        for group in ["official", "custom"] {
            let list = data
                .get(group)
                .and_then(|block| block.get("items"))
                .and_then(Value::as_array);
            for item in list.into_iter().flatten() {
                let disabled = item
                    .get("disabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if disabled {
                    continue;
                }
                let id = item.get("optionId").and_then(Value::as_str).unwrap_or("");
                if !id.is_empty() {
                    out.push(option_key(id));
                }
            }
        }
        Ok(out)
    }

    pub async fn selection(&self, account: &Account) -> AppResult<String> {
        let (status, value) = self
            .api(
                account,
                Method::GET,
                "/v1/model-services/selection",
                &[],
                None,
            )
            .await?;
        if status >= 400 {
            return Err(AppError::upstream(format!(
                "the Today selection api answered status {}",
                status
            )));
        }
        let data = unwrap_data(&value);
        let id = data
            .get("selection")
            .and_then(|block| block.get("optionId"))
            .or_else(|| data.get("optionId"))
            .and_then(Value::as_str)
            .unwrap_or("");
        Ok(id.to_string())
    }

    pub async fn select_model(&self, account: &Account, model: &str) -> AppResult<String> {
        let want = option_key(model);
        if want.is_empty() {
            return Err(AppError::config(String::from("the model name is empty")));
        }
        if let Ok(options) = self.catalog_options(account).await {
            if !options.is_empty() && !options.iter().any(|item| item == &want) {
                return Err(AppError::upstream(format!(
                    "the account cannot use model {} because the plan does not offer it",
                    model.trim()
                )));
            }
        }
        let _ = self
            .api(
                account,
                Method::PUT,
                "/v1/model-services/selection",
                &[],
                Some(json!({ "optionId": format!("model.{}", want) })),
            )
            .await;
        let after = option_key(&self.selection(account).await.unwrap_or_default());
        if after != want {
            return Err(AppError::upstream(String::from(
                "the Today account refused the requested model",
            )));
        }
        Ok(after)
    }

    pub async fn ensure_selected(&self, account: &Account, model: &str) -> AppResult<()> {
        let want = option_key(model);
        if want.is_empty() {
            return Ok(());
        }
        let current = option_key(&self.selection(account).await.unwrap_or_default());
        if current == want {
            return Ok(());
        }
        self.select_model(account, model).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_key_drops_every_known_prefix() {
        assert_eq!(
            option_key("today-deepseek-v4.1-flash"),
            "deepseek-v4.1-flash"
        );
        assert_eq!(option_key("model.glm-5.3"), "glm-5.3");
        assert_eq!(option_key("  Glm-5.3 "), "glm-5.3");
    }
}
