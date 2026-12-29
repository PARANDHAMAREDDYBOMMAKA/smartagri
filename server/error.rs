use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    User(StatusCode, &'static str),
    Internal(String),
}

pub type Result<T> = std::result::Result<T, AppError>;

pub fn bad(message: &'static str) -> AppError {
    AppError::User(StatusCode::BAD_REQUEST, message)
}

pub fn unavailable(message: &'static str) -> AppError {
    AppError::User(StatusCode::SERVICE_UNAVAILABLE, message)
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::User(status, message) => (status, message),
            Self::Internal(detail) => {
                tracing::error!("{detail}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong on our side. Try again in a minute.",
                )
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(format!("database: {e}"))
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        Self::Internal(format!("http: {}", e.without_url()))
    }
}
