use axum::http::header;
use axum::response::{IntoResponse, Response};

const INDEX: &str = include_str!("../assets/web/index.html");
const TOKENS_CSS: &str = include_str!("../assets/web/css/tokens.css");
const GLASS_CSS: &str = include_str!("../assets/web/css/glass.css");
const LAYOUT_CSS: &str = include_str!("../assets/web/css/layout.css");
const MOTION_CSS: &str = include_str!("../assets/web/css/motion.css");
const I18N_JS: &str = include_str!("../assets/web/js/i18n.js");
const PREFS_JS: &str = include_str!("../assets/web/js/prefs.js");
const API_JS: &str = include_str!("../assets/web/js/api.js");
const STORE_JS: &str = include_str!("../assets/web/js/store.js");
const COMPONENTS_JS: &str = include_str!("../assets/web/js/components.js");
const MAIN_JS: &str = include_str!("../assets/web/js/main.js");
const DOCS_HTML: &str = include_str!("../assets/web/docs.html");
const OPENAPI_YAML: &str = include_str!("../openapi.yaml");

pub async fn index() -> Response {
    ([(
            header::CONTENT_TYPE,
            "text/html; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")], INDEX).into_response()
}

pub async fn tokens() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "text/css; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        TOKENS_CSS,
    )
        .into_response()
}

pub async fn glass() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "text/css; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        GLASS_CSS,
    )
        .into_response()
}

pub async fn layout() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "text/css; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        LAYOUT_CSS,
    )
        .into_response()
}

pub async fn motion() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "text/css; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        MOTION_CSS,
    )
        .into_response()
}

pub async fn js_i18n() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        I18N_JS,
    )
        .into_response()
}

pub async fn js_prefs() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        PREFS_JS,
    )
        .into_response()
}

pub async fn js_api() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        API_JS,
    )
        .into_response()
}

pub async fn js_store() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        STORE_JS,
    )
        .into_response()
}

pub async fn js_components() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        COMPONENTS_JS,
    )
        .into_response()
}

pub async fn js_main() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        ), (header::CACHE_CONTROL, "no-store")],
        MAIN_JS,
    )
        .into_response()
}

pub async fn docs() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        DOCS_HTML,
    )
        .into_response()
}

pub async fn openapi_yaml() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/yaml; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        OPENAPI_YAML,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_openapi_spec_covers_every_api_route() {
        assert!(OPENAPI_YAML.contains("openapi: 3.0.3"));
        for path in [
            "/healthz:",
            "/openapi.yaml:",
            "/docs:",
            "/api/session:",
            "/api/login/otp:",
            "/api/login/verify:",
            "/api/logout:",
            "/api/accounts:",
            "/api/accounts/refresh:",
            "/api/accounts/remove:",
            "/api/backup:",
            "/api/restore:",
            "/api/mail/list:",
            "/api/mail/direct/accounts:",
            "/api/mail/direct/connect:",
            "/api/mail/direct/connect/status:",
            "/api/mail/direct/disconnect:",
            "/api/mail/inbox:",
            "/api/mail/get:",
            "/api/logs:",
            "/api/audit:",
            "/api/settings:",
            "/api/models:",
            "/api/model:",
        ] {
            assert!(OPENAPI_YAML.contains(path), "spec misses {}", path);
        }
        assert!(OPENAPI_YAML.contains("name: X-API-Key"));
        assert!(DOCS_HTML.contains("/openapi.yaml"));
    }
}
