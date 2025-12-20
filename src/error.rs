use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("OpenAI API error: {0}")]
    OpenAI(String),

    #[error("Cryptographic error: {0}")]
    Crypto(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("IO/System error: {0}")]
    System(#[from] std::io::Error),
    
    #[error("Logic/State error: {0}")]
    Logic(String),

    #[error("Tool execution error: {0}")]
    Tool(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let details = self.to_string();
        let (status, error_message) = match &self {
            AppError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Ledger Error"),
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
            AppError::Logic(msg) => (StatusCode::UNPROCESSABLE_ENTITY, msg.as_str()),
            AppError::Tool(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
            AppError::OpenAI(msg) => (StatusCode::BAD_GATEWAY, msg.as_str()),
            AppError::Crypto(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.as_str()),
            AppError::System(_) => (StatusCode::INTERNAL_SERVER_ERROR, "System Error"),
            AppError::Config(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Configuration Error"),
            AppError::Serialization(_) => (StatusCode::BAD_REQUEST, "Serialization Error"),
        };

        let body = Json(json!({
            "error": error_message,
            "details": details
        }));

        (status, body).into_response()
    }
}

