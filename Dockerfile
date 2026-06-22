# syntax=docker/dockerfile:1

# --- Frontend (Vue) ---
FROM node:22-bookworm-slim AS frontend
WORKDIR /app/frontend

COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci --no-audit --no-fund

COPY frontend/ ./
RUN npm run build

# --- Backend (Rust) ---
FROM rust:1-bookworm AS backend
WORKDIR /app/backend

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/migrations ./migrations

# Cache dependencies
RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src

COPY backend/src ./src
RUN touch src/main.rs && cargo build --release

# --- Runtime ---
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home /app --shell /usr/sbin/nologin mieruwebui

WORKDIR /app/backend

COPY --from=backend /app/backend/target/release/mieru-webui /app/backend/mieru-webui
COPY --from=backend /app/backend/migrations /app/backend/migrations
COPY --from=frontend /app/frontend/dist /app/frontend/dist

RUN mkdir -p /app/backend/data \
    && chown -R mieruwebui:mieruwebui /app

USER mieruwebui

ENV BIND_ADDR=0.0.0.0:8080 \
    DATABASE_URL=sqlite:./data/mieru.db?mode=rwc \
    RUST_LOG=info

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/api-docs/openapi.json >/dev/null || exit 1

CMD ["./mieru-webui"]
