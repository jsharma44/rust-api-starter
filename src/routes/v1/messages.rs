//! Message endpoints.

use axum::Json;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::middleware::{RequestId, Timestamp};
use crate::models::ApiResponse;
use crate::utils::error::AppResult;
use crate::utils::json::ValidatedJson;
use crate::validators::CreateMessageRequest;

/// Response body for message endpoints.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MessageBody {
    /// The message text.
    #[schema(example = "Hello from the API")]
    pub message: String,
}

/// `POST /api/v1/messages` — create a message (body is auto-validated).
#[utoipa::path(
    post,
    path = "/messages",
    tag = "messages",
    summary = "Create a message",
    description = "Validates and echoes back a message. The request body must contain a `message` field between 1 and 2\u{202f}000 characters.",
    request_body(
        content = CreateMessageRequest,
        description = "Message payload",
        example = json!({"message": "Hello from the API"})
    ),
    responses(
        (status = 201, description = "Message created successfully", body = ApiResponse<MessageBody>),
        (status = 400, description = "Validation error or malformed JSON", body = inline(crate::utils::error::ErrorResponse)),
        (status = 429, description = "Rate limit exceeded", body = inline(crate::utils::error::ErrorResponse)),
    )
)]
pub async fn create_message(
    RequestId(request_id): RequestId,
    Timestamp(ts): Timestamp,
    ValidatedJson(payload): ValidatedJson<CreateMessageRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<MessageBody>>)> {
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(MessageBody { message: payload.message }, request_id, ts)),
    ))
}
