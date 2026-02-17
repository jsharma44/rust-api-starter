//! Route assembly.
//!
//! This module wires together all route groups (health, v1, docs) and
//! applies route-level middleware.

pub mod health;
pub mod v1;

use axum::{Json, Router, http::StatusCode, response::IntoResponse};

use crate::core::docs;
use crate::core::state::AppState;
use crate::utils::error::{ErrorDetail, ErrorResponse};

/// Build the complete application router.
///
/// Health and API routes are registered via [`docs::build`] so they
/// appear in the generated OpenAPI specification.
pub fn router(state: AppState) -> Router {
    // OpenAPI-aware API + health routes, plus documentation routes.
    let (api_router, docs_router) = docs::build();

    Router::new().merge(api_router).merge(docs_router).fallback(fallback_handler).with_state(state)
}

/// Structured 404 JSON response for any unmatched route.
async fn fallback_handler(uri: axum::http::Uri) -> impl IntoResponse {
    let body = ErrorResponse {
        error: ErrorDetail {
            code: "NOT_FOUND".to_string(),
            message: format!("Route {} not found", uri),
        },
    };

    (StatusCode::NOT_FOUND, Json(body))
}
