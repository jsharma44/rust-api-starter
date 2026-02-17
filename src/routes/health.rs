//! Health, readiness, and liveness probe endpoints.

use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::core::state::AppState;
use crate::middleware::{RequestId, Timestamp};
use crate::models::{ApiResponse, Meta};
use crate::utils::error::AppResult;

/// Health check body.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthStatus {
    /// Overall service status (`"healthy"`, `"ready"`, or `"degraded"`).
    #[schema(example = "healthy")]
    pub status: String,
    /// Application version from `Cargo.toml`.
    #[schema(example = "0.1.0")]
    pub version: String,
    /// PostgreSQL connectivity status (only present in readiness checks).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "connected")]
    pub postgres: Option<String>,
    /// Redis connectivity status (only present in readiness checks).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "connected")]
    pub redis: Option<String>,
}

/// `GET /health` — basic health check.
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    summary = "Basic health check",
    description = "Returns the service status and version. Does not verify external dependencies — use `/health/ready` for that.",
    responses(
        (status = 200, description = "Service is running", body = ApiResponse<HealthStatus>),
    )
)]
pub async fn health_check(
    RequestId(request_id): RequestId,
    Timestamp(ts): Timestamp,
) -> Json<ApiResponse<HealthStatus>> {
    Json(ApiResponse {
        data: HealthStatus {
            status: "healthy".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            postgres: None,
            redis: None,
        },
        meta: Meta::new(request_id, ts),
    })
}

/// `GET /health/ready` — readiness probe: checks Postgres and Redis.
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    summary = "Readiness probe",
    description = "Checks connectivity to PostgreSQL and Redis. Returns `ready` when all dependencies are reachable, or `degraded` if any check fails.\n\nUse this endpoint as a **Kubernetes readiness probe**.",
    responses(
        (status = 200, description = "Dependency status report", body = ApiResponse<HealthStatus>),
        (status = 500, description = "Internal server error", body = inline(crate::utils::error::ErrorResponse)),
    )
)]
pub async fn readiness(
    RequestId(request_id): RequestId,
    Timestamp(ts): Timestamp,
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<HealthStatus>>> {
    // Check Postgres
    let pg_status = match sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.db).await {
        Ok(_) => "connected".to_string(),
        Err(e) => {
            tracing::warn!(error = %e, "postgres readiness check failed");
            "unavailable".to_string()
        }
    };

    // Check Redis
    let mut redis_conn = state.redis.clone();
    let redis_status = match redis::cmd("PING").query_async::<String>(&mut redis_conn).await {
        Ok(_) => "connected".to_string(),
        Err(e) => {
            tracing::warn!(error = %e, "redis readiness check failed");
            "unavailable".to_string()
        }
    };

    let all_ok = pg_status == "connected" && redis_status == "connected";

    Ok(Json(ApiResponse {
        data: HealthStatus {
            status: if all_ok { "ready".to_string() } else { "degraded".to_string() },
            version: env!("CARGO_PKG_VERSION").to_string(),
            postgres: Some(pg_status),
            redis: Some(redis_status),
        },
        meta: Meta::new(request_id, ts),
    }))
}

/// `GET /health/live` — liveness probe (always OK if the process is running).
#[utoipa::path(
    get,
    path = "/health/live",
    tag = "health",
    summary = "Liveness probe",
    description = "Always returns `OK` if the process is running. Use this endpoint as a **Kubernetes liveness probe**.",
    responses(
        (status = 200, description = "Service is alive", body = String, content_type = "text/plain"),
    )
)]
pub async fn liveness() -> &'static str {
    "OK"
}
