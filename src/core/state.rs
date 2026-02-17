//! Shared application state passed to every request via Axum's `State` extractor.

use redis::aio::ConnectionManager;
use sqlx::postgres::PgPool;

use crate::core::config::Config;

/// Application-wide shared state.
///
/// Cloning is cheap — all inner types are `Arc`-wrapped or connection handles.
#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Config,
    pub db: PgPool,
    pub redis: ConnectionManager,
}

impl AppState {
    #[must_use]
    pub fn new(config: Config, db: PgPool, redis: ConnectionManager) -> Self {
        Self { config, db, redis }
    }
}
