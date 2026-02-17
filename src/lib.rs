//! Enterprise-ready Rust API library crate.
//!
//! Re-exports the public API surface so `main.rs` and integration tests
//! can import from a single place.

pub mod core;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod utils;
pub mod validators;

// ── convenience re-exports ───────────────────────────────────────────

pub use core::config::Config;
pub use core::state::AppState;
pub use middleware::{REQUEST_ID_HEADER, RequestId, Timestamp};
pub use models::ApiResponse;
pub use utils::error::{AppError, AppResult};
pub use utils::json::ValidatedJson;
pub use validators::CreateMessageRequest;
