use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::{Query, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

use crate::gmail::service::AppState;
use crate::support::error::{AppError, AppResult};
use crate::today::auth;
use crate::today::client::Account;
use crate::today::session::{save_session, StoredSession};

pub async fn serve(state: AppState) -> AppResult<()> {
    let host = state.cfg.server.host.clone();
    let port = state.cfg.server.port;
    if state.cfg.server.api_key.trim().is_empty() && !is_loopback_host(&host) {
        return Err(AppError::config(format!(
            "server.host is {} but server.api_key is empty in config.json; set an api_key before binding a non loopback host",
            host
        )));
    }
    let api = Router::new()
        .route("/api/session", get(session_status))
        .route("/api/login/otp", post(login_otp))
        .route("/api/login/verify", post(login_verify))
        .route("/api/logout", post(logout))
        .route("/api/mail/list", post(mail_list))
        .route("/api/mail/inbox", post(mail_inbox))
        .route("/api/mail/get", post(mail_get))
        .route("/api/logs", get(list_logs).delete(clear_logs))
        .route("/api/settings", get(settings_view))
        .route("/api/models", get(list_models))
        .route("/api/model", post(set_model))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            require_api_key,
        ));
    let app = Router::new()
        .route("/", get(crate::web::index))
        .route("/assets/css/tokens.css", get(crate::web::tokens))
        .route("/assets/css/glass.css", get(crate::web::glass))
        .route("/assets/css/layout.css", get(crate::web::layout))
        .route("/assets/css/motion.css", get(crate::web::motion))
        .route("/assets/js/i18n.js", get(crate::web::js_i18n))
        .route("/assets/js/prefs.js", get(crate::web::js_prefs))
        .route("/assets/js/api.js", get(crate::web::js_api))
        .route("/assets/js/store.js", get(crate::web::js_store))
        .route("/assets/js/components.js", get(crate::web::js_components))
        .route("/assets/js/main.js", get(crate::web::js_main))
        .route("/healthz", get(healthz))
        .route("/openapi.yaml", get(crate::web::openapi_yaml))
        .route("/docs", get(crate::web::docs))
        .merge(api)
        .with_state(state.clone());
    let addr: SocketAddr = format!("{}:{}", host, port)
        .parse()
        .map_err(|err| AppError::config(format!("the listen address is not valid: {}", err)))?;
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|err| AppError::io(format!("the server could not bind {}: {}", addr, err)))?;
    crate::support::log::lg(&format!(
        "The Today Gmail panel is listening on {} port {}",
        host, port
    ));
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|err| AppError::io(format!("the server stopped with an error: {}", err)))
}

fn is_loopback_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host
            .parse::<std::net::IpAddr>()
            .map(|addr| addr.is_loopback())
            .unwrap_or(false)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn require_api_key(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let expected = state.cfg.server.api_key.trim();
    if expected.is_empty() {
        return next.run(request).await;
    }
    let provided = request
        .headers()
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    if constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        next.run(request).await
    } else {
        fail(AppError::auth(String::from(
            "a valid X-API-Key header is required",
        )))
    }
}

/// Sliding window limit for the login routes, keyed by route and email so
/// one address cannot be flooded with codes or guesses. Runs after the api
/// key check, so unauthenticated traffic never reaches it.
fn login_rate_limited(route: &str, email: &str, max: usize) -> bool {
    static HITS: OnceLock<Mutex<HashMap<String, Vec<Instant>>>> = OnceLock::new();
    let hits = HITS.get_or_init(|| Mutex::new(HashMap::new()));
    let now = Instant::now();
    let window = Duration::from_secs(60);
    let key = format!("{}:{}", route, email.to_lowercase());
    let mut map = match hits.lock() {
        Ok(map) => map,
        Err(poisoned) => poisoned.into_inner(),
    };
    let entry = map.entry(key).or_default();
    entry.retain(|at| now.duration_since(*at) < window);
    if entry.len() >= max {
        return true;
    }
    entry.push(now);
    false
}

fn too_many_requests() -> Response {
    let body = json!({
        "ok": false,
        "error": "rate_limited",
        "detail": "too many login attempts for this email, wait a minute and try again"
    });
    (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response()
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    crate::support::log::farewell();
    std::process::exit(0);
}

fn fail(err: AppError) -> Response {
    let status = match &err {
        AppError::Auth(_) => StatusCode::UNAUTHORIZED,
        AppError::NotFound(_) => StatusCode::NOT_FOUND,
        AppError::Config(_) | AppError::Json(_) => StatusCode::BAD_REQUEST,
        _ => StatusCode::BAD_GATEWAY,
    };
    let body = json!({ "ok": false, "error": err.label(), "detail": err.to_string() });
    (status, Json(body)).into_response()
}

async fn healthz(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "connected": state.connected_email().is_some(),
        "auth_required": !state.cfg.server.api_key.trim().is_empty(),
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn session_status(State(state): State<AppState>) -> Json<Value> {
    let email = state.connected_email();
    let tunnel = crate::net::cloudflared::status();
    Json(json!({
        "ok": true,
        "connected": email.is_some(),
        "email": email.unwrap_or_default(),
        "tunnel": tunnel
    }))
}

async fn login_otp(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let started = Instant::now();
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if login_rate_limited("otp", &email, 5) {
        state.record("POST", "/api/login/otp", 429, 0, "login code rate limited");
        return too_many_requests();
    }
    let result = auth::send_otp(&state.cfg, &email).await;
    match result {
        Ok(()) => {
            state.record(
                "POST",
                "/api/login/otp",
                200,
                started.elapsed().as_millis(),
                "login code sent",
            );
            Json(json!({ "ok": true })).into_response()
        }
        Err(err) => {
            state.record(
                "POST",
                "/api/login/otp",
                400,
                started.elapsed().as_millis(),
                "login code failed",
            );
            fail(err)
        }
    }
}

async fn login_verify(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let started = Instant::now();
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let code = body
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if login_rate_limited("verify", &email, 10) {
        state.record(
            "POST",
            "/api/login/verify",
            429,
            0,
            "session verify rate limited",
        );
        return too_many_requests();
    }
    let outcome = verify_and_store(&state, &email, &code).await;
    match outcome {
        Ok(session) => {
            state.install_session(session.clone());
            let _ = save_session(&session);
            state.record(
                "POST",
                "/api/login/verify",
                200,
                started.elapsed().as_millis(),
                "session verified",
            );
            Json(json!({ "ok": true, "email": session.email })).into_response()
        }
        Err(err) => {
            state.record(
                "POST",
                "/api/login/verify",
                400,
                started.elapsed().as_millis(),
                "session verify failed",
            );
            fail(err)
        }
    }
}

pub async fn verify_and_store(
    state: &AppState,
    email: &str,
    code: &str,
) -> AppResult<StoredSession> {
    let cookie = auth::verify_otp(&state.cfg, email, code).await?;
    let normal = auth::normalise_cookie(&cookie);
    let device = crate::today::client::device_id(&normal);
    let mut temp = Account::new(normal.clone(), device, String::new());
    let uid = state.client.resolve_uid(&temp).await?;
    temp.uid = uid.clone();
    Ok(auth::build_session(email, &normal, &uid))
}

async fn logout(State(state): State<AppState>) -> Response {
    state.logout();
    state.record("POST", "/api/logout", 200, 0, "session removed");
    Json(json!({ "ok": true })).into_response()
}

async fn mail_list(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let started = Instant::now();
    match state.list_json(body).await {
        Ok(out) => {
            let count = out
                .get("gmail_accounts")
                .and_then(Value::as_array)
                .map(|items| items.len())
                .unwrap_or(0);
            state.record(
                "POST",
                "/api/mail/list",
                200,
                started.elapsed().as_millis(),
                &format!("the list returned {} gmail accounts", count),
            );
            Json(out).into_response()
        }
        Err(err) => {
            state.record(
                "POST",
                "/api/mail/list",
                502,
                started.elapsed().as_millis(),
                "list request failed",
            );
            fail(err)
        }
    }
}

async fn mail_inbox(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let started = Instant::now();
    let from = body
        .get("from")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let to = body
        .get("to")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if from.is_empty() || to.is_empty() {
        state.record(
            "POST",
            "/api/mail/inbox",
            400,
            started.elapsed().as_millis(),
            "inbox request needs from and to",
        );
        return fail(AppError::config(String::from(
            "the inbox request needs both a from sender and a to recipient",
        )));
    }
    match state.list_json(body).await {
        Ok(out) => {
            let count = out
                .get("messages")
                .and_then(Value::as_array)
                .map(|items| items.len())
                .unwrap_or(0);
            state.record(
                "POST",
                "/api/mail/inbox",
                200,
                started.elapsed().as_millis(),
                &format!("inbox returned {} messages", count),
            );
            Json(out).into_response()
        }
        Err(err) => {
            state.record(
                "POST",
                "/api/mail/inbox",
                502,
                started.elapsed().as_millis(),
                "inbox request failed",
            );
            fail(err)
        }
    }
}

async fn mail_get(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let started = Instant::now();
    match state.get_json(body).await {
        Ok(out) => {
            state.record(
                "POST",
                "/api/mail/get",
                200,
                started.elapsed().as_millis(),
                "one email returned",
            );
            Json(out).into_response()
        }
        Err(err) => {
            let status = if matches!(err, AppError::NotFound(_)) {
                404
            } else {
                502
            };
            state.record(
                "POST",
                "/api/mail/get",
                status,
                started.elapsed().as_millis(),
                "email fetch failed",
            );
            fail(err)
        }
    }
}

async fn list_logs(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Json<Value> {
    let limit = params
        .get("limit")
        .and_then(|item| item.parse::<usize>().ok())
        .unwrap_or(200)
        .clamp(1, 500);
    Json(json!({ "ok": true, "logs": state.logs_json(limit) }))
}

async fn clear_logs(State(state): State<AppState>) -> Json<Value> {
    state.clear_logs();
    Json(json!({ "ok": true }))
}

async fn settings_view(State(state): State<AppState>) -> Json<Value> {
    let mut cfg = (*state.cfg).clone();
    let api_key_set = !cfg.server.api_key.trim().is_empty();
    cfg.server.api_key = String::new();
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "connected": state.connected_email().is_some(),
        "email": state.connected_email().unwrap_or_default(),
        "api_key_set": api_key_set,
        "config": cfg,
        "tunnel": crate::net::cloudflared::status()
    }))
}

async fn list_models(State(state): State<AppState>) -> Json<Value> {
    let selected = state.current_model();
    let mut models: Vec<String> = Vec::new();
    if state.connected_email().is_some() {
        if let Ok(account) = state.current() {
            if let Ok(found) = state.client.models(&account).await {
                models = found;
            }
        }
    }
    Json(json!({ "ok": true, "models": models, "selected": selected }))
}

async fn set_model(State(state): State<AppState>, Json(body): Json<Value>) -> Response {
    let started = Instant::now();
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    match state.set_model(&model).await {
        Ok(selected) => {
            state.record(
                "POST",
                "/api/model",
                200,
                started.elapsed().as_millis(),
                "model selection saved",
            );
            Json(json!({ "ok": true, "selected": selected })).into_response()
        }
        Err(err) => {
            state.record(
                "POST",
                "/api/model",
                400,
                started.elapsed().as_millis(),
                "model selection failed",
            );
            fail(err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_rate_limit_trips_after_max_hits() {
        let email = "ratelimit-test@example.com";
        for _ in 0..3 {
            assert!(!login_rate_limited("test-route", email, 3));
        }
        assert!(login_rate_limited("test-route", email, 3));
        // A different email has its own window.
        assert!(!login_rate_limited("test-route", "other@example.com", 3));
    }
}
