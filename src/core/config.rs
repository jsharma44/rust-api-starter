//! Application configuration loaded from environment variables.

use std::net::SocketAddr;
use std::str::FromStr;

/// Top-level application configuration.
///
/// `Debug` is implemented manually to redact `database_url` and `redis_url`
/// which typically contain credentials.
#[derive(Clone)]
pub struct Config {
    /// Address the HTTP server binds to.
    pub server_addr: SocketAddr,
    /// Application environment (development | staging | production).
    pub env: AppEnv,
    /// RUST_LOG filter string.
    pub log_filter: String,
    /// Whether to emit logs as JSON (recommended for production).
    pub log_json: bool,
    /// Global request timeout in seconds.
    pub request_timeout_secs: u64,
    /// PostgreSQL connection string.
    pub database_url: String,
    /// Maximum number of connections in the Postgres pool.
    pub database_max_connections: u32,
    /// Redis connection string.
    pub redis_url: String,
    /// Rate limit: requests allowed per second.
    pub rate_limit_per_second: u64,
    /// Rate limit: burst size (max requests in a burst).
    pub rate_limit_burst: u32,
    /// Allowed CORS origins. Use `["*"]` to allow all (development only).
    pub cors_allowed_origins: Vec<String>,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("server_addr", &self.server_addr)
            .field("env", &self.env)
            .field("log_filter", &self.log_filter)
            .field("log_json", &self.log_json)
            .field("request_timeout_secs", &self.request_timeout_secs)
            .field("database_url", &"[REDACTED]")
            .field("database_max_connections", &self.database_max_connections)
            .field("redis_url", &"[REDACTED]")
            .field("rate_limit_per_second", &self.rate_limit_per_second)
            .field("rate_limit_burst", &self.rate_limit_burst)
            .field("cors_allowed_origins", &self.cors_allowed_origins)
            .finish()
    }
}

/// Recognised deployment environments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnv {
    Development,
    Staging,
    Production,
}

impl FromStr for AppEnv {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "development" | "dev" => Ok(Self::Development),
            "staging" | "stg" => Ok(Self::Staging),
            "production" | "prod" => Ok(Self::Production),
            other => Err(format!(
                "unknown APP_ENV: '{other}' (expected: development, staging, production)"
            )),
        }
    }
}

impl AppEnv {
    pub fn is_production(&self) -> bool {
        matches!(self, Self::Production)
    }
}

impl std::fmt::Display for AppEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Development => write!(f, "development"),
            Self::Staging => write!(f, "staging"),
            Self::Production => write!(f, "production"),
        }
    }
}

impl Config {
    /// Load config from environment variables (with `.env` fallback via dotenvy).
    ///
    /// Returns an error if any explicitly-set value cannot be parsed, rather
    /// than silently falling back to a default.
    pub fn from_env() -> anyhow::Result<Self> {
        // Load .env file if present; ignore errors (file may not exist in prod).
        let _ = dotenvy::dotenv();

        let host = env_or("HOST", "0.0.0.0");
        let port = env_or("PORT", "3000");
        let server_addr: SocketAddr = format!("{host}:{port}")
            .parse()
            .map_err(|e| anyhow::anyhow!("HOST and PORT must form a valid socket address: {e}"))?;

        let env: AppEnv =
            env_or("APP_ENV", "development").parse().map_err(|e: String| anyhow::anyhow!(e))?;

        let default_log = match env {
            AppEnv::Production => "api=info,tower_http=info",
            _ => "api=debug,tower_http=debug",
        };

        let log_filter = env_or("RUST_LOG", default_log);
        let log_json = env_or("LOG_JSON", if env.is_production() { "true" } else { "false" })
            .parse::<bool>()
            .map_err(|e| anyhow::anyhow!("LOG_JSON must be 'true' or 'false': {e}"))?;

        let request_timeout_secs = env_or("REQUEST_TIMEOUT_SECS", "30")
            .parse::<u64>()
            .map_err(|e| anyhow::anyhow!("REQUEST_TIMEOUT_SECS must be a valid integer: {e}"))?;

        // In production, DATABASE_URL and REDIS_URL are required — no silent defaults.
        let database_url = if env.is_production() {
            require_env("DATABASE_URL")?
        } else {
            env_or("DATABASE_URL", "postgres://postgres:postgres@localhost:5432/api")
        };
        let database_max_connections =
            env_or("DATABASE_MAX_CONNECTIONS", "10").parse::<u32>().map_err(|e| {
                anyhow::anyhow!("DATABASE_MAX_CONNECTIONS must be a valid integer: {e}")
            })?;

        let redis_url = if env.is_production() {
            require_env("REDIS_URL")?
        } else {
            env_or("REDIS_URL", "redis://127.0.0.1:6379")
        };

        let rate_limit_per_second = env_or("RATE_LIMIT_PER_SECOND", "10")
            .parse::<u64>()
            .map_err(|e| anyhow::anyhow!("RATE_LIMIT_PER_SECOND must be a valid integer: {e}"))?;
        let rate_limit_burst = env_or("RATE_LIMIT_BURST", "30")
            .parse::<u32>()
            .map_err(|e| anyhow::anyhow!("RATE_LIMIT_BURST must be a valid integer: {e}"))?;

        let cors_allowed_origins: Vec<String> = env_or("CORS_ALLOWED_ORIGINS", "*")
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Ok(Self {
            server_addr,
            env,
            log_filter,
            log_json,
            request_timeout_secs,
            database_url,
            database_max_connections,
            redis_url,
            rate_limit_per_second,
            rate_limit_burst,
            cors_allowed_origins,
        })
    }
}

/// Read an env var or return a default.
fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Read an env var, failing with a descriptive error if not set.
fn require_env(key: &str) -> anyhow::Result<String> {
    std::env::var(key).map_err(|_| anyhow::anyhow!("{key} is required but not set"))
}
