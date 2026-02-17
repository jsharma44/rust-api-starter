# ── Build stage ───────────────────────────────────────────────────────
FROM rust:1.85-slim-bookworm AS builder

WORKDIR /app

# Cache dependencies in a separate layer.
COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
RUN mkdir -p src \
    && echo "fn main() {}" > src/main.rs \
    && echo "" > src/lib.rs \
    && cargo build --release 2>/dev/null; \
    rm -rf src

# Build the actual application.
COPY . .
RUN touch src/main.rs src/lib.rs && cargo build --release

# ── Runtime stage ─────────────────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd -r appuser && useradd -r -g appuser appuser
USER appuser

RUN apt-get update && apt-get install -y --no-install-recommends \
    wget \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/api /usr/local/bin/api

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget -qO- http://localhost:3000/health/live || exit 1

CMD ["api"]
