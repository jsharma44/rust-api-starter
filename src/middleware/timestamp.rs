//! Middleware that generates a single timestamp shared between the JSON body
//! (`meta.timestamp`) and the `X-Response-Timestamp` response header.
//!
//! The timestamp is created **before** the handler runs and stored in request
//! extensions.  Handlers read it via the [`Timestamp`] extractor, and the
//! middleware copies the same value to the response header — guaranteeing they
//! are always identical.

use axum::extract::FromRequestParts;
use axum::extract::Request;
use axum::http::request::Parts;
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use chrono::{DateTime, Utc};

static HEADER_NAME: HeaderName = HeaderName::from_static("x-response-timestamp");

// ── extension type (crate-internal) ──────────────────────────────────

/// Stored in request extensions by the middleware so the extractor and the
/// response-header logic share the exact same instant.
#[derive(Clone, Copy)]
struct ResponseTimestamp(DateTime<Utc>);

// ── middleware function ──────────────────────────────────────────────

/// Generates a timestamp, stores it in request extensions, calls the inner
/// handler, then writes the same value as the `X-Response-Timestamp` header.
pub async fn set_response_timestamp(mut request: Request, next: Next) -> Response {
    let now = Utc::now();
    request.extensions_mut().insert(ResponseTimestamp(now));

    let mut response = next.run(request).await;

    // Format with `Z` suffix and fixed microsecond precision — identical
    // to chrono's default serde serialisation of `DateTime<Utc>`.
    if let Ok(value) = HeaderValue::from_str(&now.format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()) {
        response.headers_mut().insert(HEADER_NAME.clone(), value);
    }

    response
}

// ── extractor ────────────────────────────────────────────────────────

/// Extracts the response timestamp set by [`set_response_timestamp`].
///
/// If the middleware has not run (e.g. in tests), falls back to `Utc::now()`.
pub struct Timestamp(pub DateTime<Utc>);

impl<S> FromRequestParts<S> for Timestamp
where
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let ts =
            parts.extensions.get::<ResponseTimestamp>().map(|rt| rt.0).unwrap_or_else(Utc::now);

        Ok(Timestamp(ts))
    }
}
