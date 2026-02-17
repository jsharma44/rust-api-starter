# Enterprise Rust API Starter

A modern, production-ready REST API starter built with **Axum 0.8**, **Tokio**, **PostgreSQL**, **Redis**, and best-in-class Rust libraries.

> **Using this template?** Update the placeholder URLs to match your project:
> - `Cargo.toml` — `repository` field
> - `src/core/docs.rs` — `contact.url` and `servers` entries (staging/production URLs)
> - `LICENSE` — copyright holder name

## Project Structure

```
src/
├── main.rs                    # Minimal entry point: config → server::run()
├── lib.rs                     # Module tree + public re-exports
├── core/
│   ├── config.rs              # Env-based config with dotenvy (.env) support
│   ├── docs.rs                # OpenAPI spec + Stoplight Elements UI
│   ├── server.rs              # Server bootstrap: tracing, DB, Redis, middleware, serve
│   └── state.rs               # AppState (PgPool, Redis, Config)
├── middleware/
│   ├── mod.rs                 # Custom middleware barrel export
│   ├── request_id.rs          # RequestId extractor (reads x-request-id header)
│   └── timestamp.rs           # Timestamp middleware + extractor (shared between header & body)
├── models/
│   ├── mod.rs
│   └── response.rs            # ApiResponse<T>, PaginatedResponse<T>, Meta
├── routes/
│   ├── mod.rs                 # Top-level router: merge API + docs + health + fallback
│   ├── health.rs              # /health, /health/ready (DB + Redis), /health/live
│   └── v1/
│       ├── mod.rs             # v1 sub-router assembly
│       ├── root.rs            # GET /api/v1/
│       └── messages.rs        # POST /api/v1/messages (validated)
├── utils/
│   ├── error.rs               # AppError enum → structured JSON error responses
│   └── json.rs                # ValidatedJson<T>: extract + validate in one step
├── validators/
│   ├── mod.rs
│   └── message.rs             # CreateMessageRequest with validator derive
migrations/                    # SQLx migration files (run automatically at startup)
```

## Features

| Feature | Detail |
|---|---|
| **PostgreSQL** | Connection pool via SQLx with compile-time query checking |
| **Redis** | Async connection manager for caching |
| **Rate Limiting** | Per-IP rate limiting via tower_governor with `X-RateLimit-*` response headers |
| **Request ID** | UUID v4 in every response — both as `X-Request-Id` header and in the JSON `meta.request_id` field |
| **Versioned API** | Routes under `/api/v1/...` — easy to add v2 later |
| **OpenAPI Docs** | Auto-generated YAML spec + Stoplight Elements UI at `/docs` |
| **Structured Errors** | Every error returns `{ error: { code, message } }` with `From` impls for sqlx and Redis errors |
| **ValidatedJson** | Validates request bodies automatically on extraction |
| **CORS** | Environment-aware: permissive in development, configurable origins in staging/production |
| **Middleware Stack** | CatchPanic (outermost) → CORS → RequestId → Tracing → Rate Limit → Security Headers → Timestamp → Timeout → Compression |
| **Graceful Shutdown** | Handles SIGINT + SIGTERM, drains the database pool before exit |
| **Env Config** | `.env` via dotenvy; `DATABASE_URL` and `REDIS_URL` are **required** in production (no silent defaults) |
| **JSON Logging** | `LOG_JSON=true` for production (structured tracing) |
| **Health Probes** | `/health`, `/health/ready` (DB + Redis checks), `/health/live` — Kubernetes-ready |
| **Pagination Model** | `PaginatedResponse<T>` with `PaginationMeta` ready to use |
| **Migrations** | SQLx migrations with `sqlx::migrate!()` at startup |
| **Docker** | Multi-stage `Dockerfile` with non-root user |
| **CI** | GitHub Actions workflow: fmt, clippy, build, test |

## Endpoints

| Method | Path | Status | Description |
|--------|------|--------|-------------|
| GET | `/health` | 200 | Basic health check with version |
| GET | `/health/ready` | 200 | Readiness probe — checks Postgres and Redis |
| GET | `/health/live` | 200 | Liveness probe |
| GET | `/api/v1/` | 200 | Welcome message |
| POST | `/api/v1/messages` | 201 | Create message (validated body) |
| GET | `/docs` | 200 | Stoplight Elements interactive API docs |
| GET | `/api-docs/openapi.yaml` | 200 | OpenAPI YAML spec |

## Response Format

Every success response follows this structure, including the `request_id` for log correlation:

```json
{
  "data": { "..." },
  "meta": {
    "request_id": "550e8400-e29b-41d4-a716-446655440000",
    "timestamp": "2026-02-17T12:00:00Z"
  }
}
```

Error responses return:

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "message must be between 1 and 2000 characters"
  }
}
```

## Response Headers

Every response includes:

| Header | Description |
|--------|-------------|
| `X-Request-Id` | Unique UUID for request tracing (also in JSON `meta.request_id`) |
| `X-Response-Timestamp` | RFC 3339 server timestamp (mirrors JSON `meta.timestamp`) |
| `X-RateLimit-Limit` | Max requests allowed in window |
| `X-RateLimit-Remaining` | Requests remaining in current window |
| `X-RateLimit-After` | Seconds until rate limit resets |

Security headers are set on every response:

| Header | Value |
|--------|-------|
| `X-Content-Type-Options` | `nosniff` |
| `X-Frame-Options` | `DENY` |
| `X-XSS-Protection` | `1; mode=block` |
| `Referrer-Policy` | `no-referrer` |

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (stable, edition 2024)
- [Docker](https://www.docker.com/) (for Postgres and Redis)
- [Bacon](https://dystroy.org/bacon/) for hot reload (optional)

```bash
cargo install --locked bacon
```

### Setup

```bash
# 1. Start Postgres 18 and Redis 8
docker compose up -d

# 2. Copy and configure environment
cp .env.example .env

# 3. Run the server (migrations run automatically)
cargo run

# Or with hot reload
bacon run
```

### Docker Build

```bash
# Build the container
docker build -t api .

# Run (requires Postgres and Redis to be reachable)
docker run -p 3000:3000 --env-file .env api
```

### Docker Compose (development services)

```bash
# Start services in background
docker compose up -d

# View logs
docker compose logs -f

# Stop services (data persists in volumes)
docker compose down

# Stop and remove all data
docker compose down -v
```

The server starts at `http://localhost:3000` by default. Visit `http://localhost:3000/docs` for the interactive API documentation.

### Example Requests

```bash
# Health check
curl -i http://localhost:3000/health

# Readiness (checks DB + Redis)
curl -i http://localhost:3000/health/ready

# Welcome
curl -i http://localhost:3000/api/v1/

# Create a message (returns 201 Created)
curl -i -X POST http://localhost:3000/api/v1/messages \
  -H "Content-Type: application/json" \
  -d '{"message": "Hello from the API"}'
```

Note the `X-Request-Id` and `X-RateLimit-*` headers in every response.

### Migrations

```bash
# Install sqlx CLI
cargo install sqlx-cli --no-default-features --features postgres

# Create a new migration
sqlx migrate add create_users_table

# Run migrations (also run automatically on server start)
sqlx migrate run
```

## Configuration

All configuration is loaded from environment variables (with `.env` fallback via dotenvy).

> **Production safety:** `DATABASE_URL` and `REDIS_URL` are **required** when `APP_ENV=production` — the server will refuse to start if they are missing, instead of falling back to localhost defaults.

| Variable | Default | Description |
|----------|---------|-------------|
| `APP_ENV` | `development` | Environment: `development`, `staging`, `production` |
| `HOST` | `0.0.0.0` | Server bind host |
| `PORT` | `3000` | Server bind port |
| `RUST_LOG` | `api=debug,tower_http=debug` | Tracing filter (auto-adjusts for production) |
| `LOG_JSON` | `false` | Emit logs as JSON (recommended for production) |
| `REQUEST_TIMEOUT_SECS` | `30` | Global request timeout |
| `DATABASE_URL` | `postgres://...localhost.../api` | PostgreSQL connection string (**required in production**) |
| `DATABASE_MAX_CONNECTIONS` | `10` | Max connections in Postgres pool |
| `REDIS_URL` | `redis://127.0.0.1:6379` | Redis connection string (**required in production**) |
| `RATE_LIMIT_PER_SECOND` | `10` | Requests allowed per second (per IP) |
| `RATE_LIMIT_BURST` | `30` | Burst size for rate limiter |
| `CORS_ALLOWED_ORIGINS` | `*` | Comma-separated origins; `*` allows all (always permissive in development) |

## Middleware Stack

Layers execute from outermost to innermost on requests (reverse on responses). The ordering ensures:

1. **CatchPanic** (outermost) — catches panics from any layer
2. **CORS** — handles pre-flight requests early
3. **SetRequestId / PropagateRequestId** — assigns UUID before tracing
4. **Tracing** — logs every request including rate-limited ones
5. **Rate Limiter** — rejects excess traffic before heavy work
6. **Sensitive Headers** — redacts `Authorization` from logs
7. **Security Headers** — adds `X-Content-Type-Options`, `X-Frame-Options`, etc.
8. **Response Timestamp** — sets `X-Response-Timestamp` header (RFC 3339)
9. **Timeout** — returns 408 if handler exceeds the configured timeout
10. **Compression** (innermost) — gzip response bodies

## CI

The GitHub Actions workflow (`.github/workflows/ci.yml`) runs on every push and PR to `master`/`main`:

1. `cargo fmt --check` — formatting
2. `cargo clippy -- -D warnings` — lints
3. `cargo build --release` — compilation
4. `cargo test` — tests

## Tech Stack

- **[Axum 0.8](https://github.com/tokio-rs/axum)** — Web framework
- **[Tokio](https://tokio.rs/)** — Async runtime
- **[SQLx](https://github.com/launchbadge/sqlx)** — Async Postgres with connection pooling
- **[Redis](https://github.com/redis-rs/redis-rs)** — Async Redis with connection manager
- **[tower_governor](https://github.com/benwis/tower-governor)** — Per-IP rate limiting with headers
- **[tower-http](https://github.com/tower-rs/tower-http)** — Middleware (CORS, tracing, compression, request-id, timeout, catch-panic)
- **[utoipa](https://github.com/juhaku/utoipa)** — OpenAPI YAML spec generation
- **[Stoplight Elements](https://github.com/stoplightio/elements)** — Interactive API documentation UI
- **[serde](https://serde.rs/)** — Serialization / deserialization
- **[validator](https://github.com/Keats/validator)** — Request validation
- **[thiserror](https://github.com/dtolnay/thiserror)** — Error derivation
- **[dotenvy](https://github.com/allan2/dotenvy)** — `.env` file loading
- **[chrono](https://github.com/chronotope/chrono)** — Timestamps
- **[uuid](https://github.com/uuid-rs/uuid)** — Request IDs
- **[mimalloc](https://github.com/purpleprotocol/mimalloc_rust)** — High-performance memory allocator

## License

This project is licensed under the [MIT License](LICENSE).
