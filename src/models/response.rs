//! Standard API response envelopes.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

// ── success envelope ─────────────────────────────────────────────────

/// Standard success response envelope.
///
/// ```json
/// {
///   "data": { ... },
///   "meta": { "request_id": "...", "timestamp": "..." }
/// }
/// ```
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse<T> {
    pub data: T,
    pub meta: Meta,
}

impl<T: Serialize> ApiResponse<T> {
    #[must_use]
    pub fn new(data: T, request_id: String, timestamp: DateTime<Utc>) -> Self {
        Self { data, meta: Meta::new(request_id, timestamp) }
    }
}

/// Metadata attached to every response.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Meta {
    /// The unique request identifier (propagated from the `x-request-id` header).
    pub request_id: String,
    pub timestamp: DateTime<Utc>,
}

impl Meta {
    #[must_use]
    pub fn new(request_id: String, timestamp: DateTime<Utc>) -> Self {
        Self { request_id, timestamp }
    }
}

// ── paginated response ───────────────────────────────────────────────

/// Response envelope with pagination info.
///
/// Ready-made template for list endpoints. Not yet used — will be
/// needed once a collection endpoint (e.g. `GET /api/v1/messages`) is added.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub meta: Meta,
    pub pagination: PaginationMeta,
}

/// Pagination metadata.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PaginationMeta {
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
    pub total_pages: u64,
}

impl PaginationMeta {
    #[must_use]
    pub fn new(page: u64, per_page: u64, total: u64) -> Self {
        let total_pages = if per_page == 0 || total == 0 { 0 } else { total.div_ceil(per_page) };
        Self { page, per_page, total, total_pages }
    }
}
