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
