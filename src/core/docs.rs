//! OpenAPI specification and interactive documentation UI.

use axum::Router;
use axum::response::Html;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::core::state::AppState;
use crate::routes::{health, v1};

/// OpenAPI spec definition.
///
/// Schemas are registered here; paths are collected automatically via
/// [`utoipa_axum`] route macros in each handler module.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Enterprise Rust API",
        version = "0.1.0",
        description = "Production-ready REST API built with Axum 0.8, PostgreSQL, and Redis.\n\n## Response Envelope\n\nAll successful responses follow a consistent envelope with `data` and `meta` fields. The `meta` object includes a unique `request_id` (UUID v4) and a `timestamp` (ISO 8601) for every response.\n\n## Error Format\n\nAll errors return a structured JSON body: `{ \"error\": { \"code\": \"ERROR_CODE\", \"message\": \"...\" } }`.\n\nCommon error codes: `VALIDATION_ERROR`, `INVALID_JSON`, `NOT_FOUND`, `UNAUTHORIZED`, `FORBIDDEN`, `CONFLICT`, `TOO_MANY_REQUESTS`, `INTERNAL_ERROR`.\n\n## Rate Limiting\n\nAll endpoints are rate limited per IP address. Check these response headers:\n- `X-RateLimit-Limit` — max requests per window\n- `X-RateLimit-Remaining` — requests left in current window\n- `X-RateLimit-After` — seconds until the window resets\n\n## Request Tracing\n\nEvery response includes `X-Request-Id` and `X-Response-Timestamp` headers. The request ID is also present in the JSON body at `meta.request_id` for log correlation.",
        contact(
            name = "API Support",
            url = "https://github.com/example/rust-api-starter",
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT",
        ),
    ),
    servers(
        (url = "http://localhost:3000", description = "Local development"),
        (url = "https://staging.example.com", description = "Staging"),
        (url = "https://api.example.com", description = "Production"),
    ),
    tags(
        (name = "health", description = "Health-check and infrastructure probe endpoints for monitoring and orchestration (e.g. Kubernetes liveness / readiness probes)."),
        (name = "general", description = "General-purpose API endpoints."),
        (name = "messages", description = "Message creation and management endpoints."),
    ),
    components(schemas(
        // Success envelopes
        crate::models::ApiResponse<v1::messages::MessageBody>,
        crate::models::ApiResponse<health::HealthStatus>,
        crate::models::Meta,
        // Request bodies
        crate::validators::CreateMessageRequest,
        // Data schemas
        v1::messages::MessageBody,
        health::HealthStatus,
        // Error schemas
        crate::utils::error::ErrorResponse,
        crate::utils::error::ErrorDetail,
    ))
)]
struct ApiDoc;

/// Build the versioned API router and return it together with a documentation
/// router that serves the YAML spec and the Stoplight Elements UI.
///
/// Returns `(api_router, docs_router)` so the caller can merge both into the
/// top-level router independently.
///
/// Health routes are registered here (not in `routes::router`) so they are
/// included in the generated OpenAPI spec.
pub fn build() -> (Router<AppState>, Router<AppState>) {
    // Collect OpenAPI paths from route macros.
    let (api_router, openapi) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        // Health / readiness / liveness (not versioned).
        .routes(utoipa_axum::routes!(health::health_check))
        .routes(utoipa_axum::routes!(health::readiness))
        .routes(utoipa_axum::routes!(health::liveness))
        // Versioned API routes.
        .nest("/api/v1", v1::routes())
        .split_for_parts();

    let openapi_yaml = openapi.to_yaml().expect("failed to serialise OpenAPI spec to YAML");

    let docs_router = Router::new()
        .route(
            "/api-docs/openapi.yaml",
            axum::routing::get(move || async move {
                ([(axum::http::header::CONTENT_TYPE, "application/yaml")], openapi_yaml)
            }),
        )
        .route("/docs", axum::routing::get(stoplight_ui))
        .route("/docs/", axum::routing::get(stoplight_ui));

    (api_router, docs_router)
}

/// Serves the Stoplight Elements interactive API documentation page.
async fn stoplight_ui() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>API Docs — Enterprise Rust API</title>
  <link rel="stylesheet" href="https://unpkg.com/@stoplight/elements@8/styles.min.css" />
  <script src="https://unpkg.com/@stoplight/elements@8/web-components.min.js" async></script>
  <style>
    html, body { margin: 0; padding: 0; height: 100%; }
  </style>
</head>
<body>
  <elements-api
    apiDescriptionUrl="/api-docs/openapi.yaml"
    router="hash"
    layout="sidebar"
    tryItCredentialsPolicy="same-origin"
  />
</body>
</html>"#,
    )
}
