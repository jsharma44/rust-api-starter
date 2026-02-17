//! Centralised error type with structured JSON responses.

use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use utoipa::ToSchema;
use validator::ValidationErrors;

// ── public result alias ──────────────────────────────────────────────

/// Convenience alias used throughout the application.
pub type AppResult<T> = Result<T, AppError>;

// ── error enum ───────────────────────────────────────────────────────

/// Application error type.  Each variant maps to an HTTP status code and
/// is serialised as a structured JSON body for the client.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("validation failed")]
    Validation(#[from] ValidationErrors),

    #[error("invalid request body")]
    BadRequest(String),

    #[error("invalid JSON payload")]
    JsonRejection(#[from] JsonRejection),

    #[error("resource not found: {0}")]
    NotFound(String),

    #[error("unauthorized")]
    Unauthorized,

    #[error("forbidden")]
    Forbidden,

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("unprocessable entity: {0}")]
    UnprocessableEntity(String),

    #[error("too many requests")]
    TooManyRequests,

    #[error("internal server error")]
    Internal(String),
}

// ── From impls for infrastructure errors ─────────────────────────────

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Self::NotFound("resource not found".to_string()),
            sqlx::Error::Database(ref db_err) => {
                // PostgreSQL unique-violation code = 23505
                if db_err.code().is_some_and(|c| c == "23505") {
                    Self::Conflict("resource already exists".to_string())
                } else {
                    tracing::error!(error = %err, "database error");
                    Self::Internal("database error".to_string())
                }
            }
            other => {
                tracing::error!(error = %other, "database error");
                Self::Internal("database error".to_string())
            }
        }
    }
}

impl From<redis::RedisError> for AppError {
    fn from(err: redis::RedisError) -> Self {
        tracing::error!(error = %err, "redis error");
        Self::Internal("cache error".to_string())
    }
}

// ── IntoResponse ─────────────────────────────────────────────────────

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self {
            AppError::Validation(errs) => {
                (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", errs.to_string())
            }
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "BAD_REQUEST", msg.clone()),
            AppError::JsonRejection(rej) => {
                (StatusCode::BAD_REQUEST, "INVALID_JSON", rej.body_text())
            }
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "NOT_FOUND", msg.clone()),
            AppError::Unauthorized => {
                (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", "Authentication required".to_string())
            }
            AppError::Forbidden => {
                (StatusCode::FORBIDDEN, "FORBIDDEN", "Insufficient permissions".to_string())
            }
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "CONFLICT", msg.clone()),
            AppError::UnprocessableEntity(msg) => {
                (StatusCode::UNPROCESSABLE_ENTITY, "UNPROCESSABLE_ENTITY", msg.clone())
            }
            AppError::TooManyRequests => (
                StatusCode::TOO_MANY_REQUESTS,
                "TOO_MANY_REQUESTS",
                "Rate limit exceeded".to_string(),
            ),
            AppError::Internal(msg) => {
                tracing::error!(error = %msg, "internal server error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    "An unexpected error occurred".to_string(),
                )
            }
        };

        let body = ErrorResponse { error: ErrorDetail { code: code.to_string(), message } };

        (status, Json(body)).into_response()
    }
}

// ── response body ────────────────────────────────────────────────────

/// Top-level error envelope returned to clients.
///
/// ```json
/// {
///   "error": {
///     "code": "VALIDATION_ERROR",
///     "message": "message must be between 1 and 2000 characters"
///   }
/// }
/// ```
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    /// The error detail.
    pub error: ErrorDetail,
}

/// Structured error detail.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorDetail {
    /// Machine-readable error code (e.g. `"VALIDATION_ERROR"`, `"NOT_FOUND"`).
    #[schema(example = "VALIDATION_ERROR")]
    pub code: String,
    /// Human-readable description of what went wrong.
    #[schema(example = "message must be between 1 and 2000 characters")]
    pub message: String,
}
