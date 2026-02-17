//! Version 1 API routes.

pub mod messages;
pub mod root;

use utoipa_axum::router::OpenApiRouter;

use crate::core::state::AppState;

/// Assemble all `/api/v1` routes.
pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(utoipa_axum::routes!(root::root_handler))
        .routes(utoipa_axum::routes!(messages::create_message))
}
