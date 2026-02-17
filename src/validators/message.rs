//! Message request validators.

use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

/// Body for `POST /api/v1/messages`.
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateMessageRequest {
    /// Message text (1–2 000 characters).
    #[validate(length(
        min = 1,
        max = 2000,
        message = "message must be between 1 and 2000 characters"
    ))]
    pub message: String,
}
