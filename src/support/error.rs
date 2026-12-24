use std::fmt;

#[derive(Debug, Clone)]
pub enum AppError {
    Config(String),
    Http(String),
    Json(String),
    Io(String),
    Upstream(String),
    Auth(String),
    NotFound(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Config(msg) => write!(f, "{}", msg),
            AppError::Http(msg) => write!(f, "{}", msg),
            AppError::Json(msg) => write!(f, "{}", msg),
            AppError::Io(msg) => write!(f, "{}", msg),
            AppError::Upstream(msg) => write!(f, "{}", msg),
            AppError::Auth(msg) => write!(f, "{}", msg),
            AppError::NotFound(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl AppError {
    pub fn config(msg: String) -> Self {
        AppError::Config(msg)
    }
    pub fn http(msg: String) -> Self {
        AppError::Http(msg)
    }
    pub fn json(msg: String) -> Self {
        AppError::Json(msg)
    }
    pub fn io(msg: String) -> Self {
        AppError::Io(msg)
    }
    pub fn upstream(msg: String) -> Self {
        AppError::Upstream(msg)
    }
    pub fn auth(msg: String) -> Self {
        AppError::Auth(msg)
    }
    pub fn not_found(msg: String) -> Self {
        AppError::NotFound(msg)
    }
    pub fn label(&self) -> &'static str {
        match self {
            AppError::Config(_) => "config_error",
            AppError::Http(_) => "http_error",
            AppError::Json(_) => "json_error",
            AppError::Io(_) => "io_error",
            AppError::Upstream(_) => "today_error",
            AppError::Auth(_) => "auth_error",
            AppError::NotFound(_) => "not_found",
        }
    }
}
