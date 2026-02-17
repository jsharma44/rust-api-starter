//! Custom middleware.
//!
//! Add application-level middleware here (authentication, request logging,
//! tenant resolution, etc.).  Each middleware gets its own submodule.

mod request_id;
mod timestamp;

pub use request_id::{REQUEST_ID_HEADER, RequestId};
pub use timestamp::{Timestamp, set_response_timestamp};
