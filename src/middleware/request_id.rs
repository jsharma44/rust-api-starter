//! `RequestId` extractor — reads the `x-request-id` header set by
//! [`tower_http::request_id::SetRequestIdLayer`].

use axum::extract::FromRequestParts;
use axum::http::HeaderName;
use axum::http::request::Parts;

/// The header name used for request ID propagation.
///
/// Shared constant so the middleware stack and the extractor always agree.
pub static REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

/// Extracts the `x-request-id` header value from the incoming request.
///
/// This extractor never fails: if the header is missing it yields an empty
/// string.  Pair it with [`SetRequestIdLayer`] to guarantee every request
/// carries an identifier.
pub struct RequestId(pub String);

impl<S> FromRequestParts<S> for RequestId
where
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let id = parts
            .headers
            .get(&REQUEST_ID_HEADER)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();

        Ok(RequestId(id))
    }
}
