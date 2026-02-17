//! Root / welcome endpoint.

use axum::Json;

use crate::middleware::{RequestId, Timestamp};
use crate::models::ApiResponse;
use crate::routes::v1::messages::MessageBody;

/// `GET /api/v1/` — welcome message.
#[utoipa::path(
    get,
    path = "/",
    tag = "general",
    summary = "API welcome",
    description = "Returns a welcome message. Useful for verifying the API is reachable and responding.",
    responses(
        (status = 200, description = "Welcome message", body = ApiResponse<MessageBody>),
    )
)]
pub async fn root_handler(
    RequestId(request_id): RequestId,
    Timestamp(ts): Timestamp,
) -> Json<ApiResponse<MessageBody>> {
    Json(ApiResponse::new(
        MessageBody { message: "Welcome to the API".to_string() },
        request_id,
        ts,
    ))
}
