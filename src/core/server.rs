//! Server bootstrap: tracing, database, Redis, middleware stack, and HTTP server.

use std::net::SocketAddr;
use std::time::Duration;

use axum::http::{HeaderName, HeaderValue, Method, StatusCode};
use axum::serve;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tokio::signal;
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    sensitive_headers::SetSensitiveHeadersLayer,
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::core::config::{AppEnv, Config};
use crate::core::state::AppState;
use crate::middleware::REQUEST_ID_HEADER;
use crate::routes;

/// Initialise subsystems and run the HTTP server until shutdown.
pub async fn run(config: Config) -> anyhow::Result<()> {
    init_tracing(&config);

    let db = connect_postgres(&config).await?;
    let redis = connect_redis(&config).await?;

    let state = AppState::new(config.clone(), db.clone(), redis);
    let app = routes::router(state);

    // ── middleware stack ──────────────────────────────────────────────

    // CORS — permissive in development, restricted otherwise.
    let cors = build_cors_layer(&config);

    // Rate limiter
    let governor_config = GovernorConfigBuilder::default()
        .per_second(config.rate_limit_per_second)
        .burst_size(config.rate_limit_burst)
        .use_headers()
        .finish()
        .ok_or_else(|| anyhow::anyhow!("invalid rate limiter configuration"))?;

    // Layers are applied inside-out: the last `.layer()` call is the
    // outermost middleware.  The ordering below ensures:
    //   Request → CatchPanic → CORS → SetRequestId → PropagateRequestId
    //          → Trace → Governor → SensitiveHeaders → SecurityHeaders
    //          → Timestamp → Timeout → Compression → Handler
    let app = app
        // ── innermost ────────────────────────────────────────────
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(config.request_timeout_secs),
        ))
        // Security headers
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-frame-options"),
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-xss-protection"),
            HeaderValue::from_static("1; mode=block"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("no-referrer"),
        ))
        // Response timestamp header (mirrors meta.timestamp in the JSON body).
        .layer(axum::middleware::from_fn(crate::middleware::set_response_timestamp))
        .layer(SetSensitiveHeadersLayer::new(std::iter::once(axum::http::header::AUTHORIZATION)))
        // Rate limiting — applied before heavy work but after tracing so
        // that rejected requests still appear in logs.
        .layer(GovernorLayer::new(governor_config))
        // Tracing — outside rate limiter so every request is logged.
        .layer(TraceLayer::new_for_http())
        // Request-id — set before tracing so trace spans include the id.
        .layer(PropagateRequestIdLayer::new(REQUEST_ID_HEADER.clone()))
        .layer(SetRequestIdLayer::new(REQUEST_ID_HEADER.clone(), MakeRequestUuid))
        // CORS — outermost functional layer (handles pre-flight early).
        .layer(cors)
        // ── outermost ────────────────────────────────────────────
        // CatchPanic wraps everything so a panic in any layer still
        // produces a 500 response instead of dropping the connection.
        .layer(CatchPanicLayer::new());

    // ── bind & serve ─────────────────────────────────────────────────
    let listener = TcpListener::bind(config.server_addr).await?;
    tracing::info!(
        addr = %config.server_addr,
        env  = %config.env,
        "server started"
    );

    serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    // ── cleanup ──────────────────────────────────────────────────────
    tracing::info!("draining database pool…");
    db.close().await;
    tracing::info!("shutdown complete");

    Ok(())
}

// ── private helpers ──────────────────────────────────────────────────

fn init_tracing(config: &Config) {
    let env_filter = tracing_subscriber::EnvFilter::new(&config.log_filter);
    let registry = tracing_subscriber::registry().with(env_filter);

    if config.log_json {
        registry.with(tracing_subscriber::fmt::layer().json()).init();
    } else {
        registry.with(tracing_subscriber::fmt::layer()).init();
    }
}

/// Build a [`CorsLayer`] that allows all origins in development and only
/// the configured origins in staging / production.
fn build_cors_layer(config: &Config) -> CorsLayer {
    let allow_all =
        config.env == AppEnv::Development || config.cors_allowed_origins.iter().any(|o| o == "*");

    if allow_all {
        CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any)
    } else {
        let origins: Vec<HeaderValue> = config
            .cors_allowed_origins
            .iter()
            .filter_map(|o| o.parse::<HeaderValue>().ok())
            .collect();

        let allowed_methods = [
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ];

        let allowed_headers = [
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
            axum::http::header::ACCEPT,
            REQUEST_ID_HEADER.clone(),
        ];

        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods(allowed_methods)
            .allow_headers(allowed_headers)
    }
}

async fn connect_postgres(config: &Config) -> anyhow::Result<sqlx::PgPool> {
    tracing::info!("connecting to postgres…");

    let pool = PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(60))
        .max_lifetime(Duration::from_secs(30 * 60))
        .connect(&config.database_url)
        .await?;

    sqlx::migrate!().run(&pool).await?;
    tracing::info!("postgres connected, migrations applied");

    Ok(pool)
}

async fn connect_redis(config: &Config) -> anyhow::Result<redis::aio::ConnectionManager> {
    tracing::info!("connecting to redis…");

    let client = redis::Client::open(config.redis_url.as_str())?;
    let conn = redis::aio::ConnectionManager::new(client).await?;
    tracing::info!("redis connected");

    Ok(conn)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = signal::ctrl_c().await {
            tracing::error!(error = %e, "failed to listen for Ctrl-C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(e) => {
                tracing::error!(error = %e, "failed to listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => tracing::info!("received SIGINT, shutting down"),
        () = terminate => tracing::info!("received SIGTERM, shutting down"),
    }
}
