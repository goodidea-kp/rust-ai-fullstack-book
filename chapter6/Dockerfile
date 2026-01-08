# syntax=docker/dockerfile:1

# --- Builder stage: build frontend (WASM) and backend (Rust) ---
FROM rust:1.92-bullseye AS build
WORKDIR /app

# Install system dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    wget \
    ca-certificates \
    binaryen \
    && rm -rf /var/lib/apt/lists/*

# Install wasm target and wasm-bindgen-cli, plus prebuilt trunk to avoid compiling heavy deps
ARG TRUNK_VERSION=0.21.14
ARG TARGETARCH
RUN rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli \
    && ARCH="${TARGETARCH}"; if [ -z "$ARCH" ]; then ARCH="$(dpkg --print-architecture)"; fi; \
    case "$ARCH" in \
      amd64|x86_64) TARCH="x86_64" ;; \
      arm64|aarch64) TARCH="aarch64" ;; \
      *) echo "Unsupported architecture: $ARCH" && exit 1 ;; \
    esac; \
    wget -qO /tmp/trunk.tar.gz "https://github.com/thedodd/trunk/releases/download/v${TRUNK_VERSION}/trunk-${TARCH}-unknown-linux-musl.tar.gz" \
    && tar -xzf /tmp/trunk.tar.gz -C /usr/local/bin trunk \
    && chmod +x /usr/local/bin/trunk \
    && /usr/local/bin/trunk --version

# Use distro-provided binaryen (wasm-opt) installed above

# Copy full workspace (simple, robust; relies on Docker layer cache)
COPY . .

# Build frontend release artifacts
WORKDIR /app/frontend
# Create wrapper script for wasm-opt that enables proposals used by Rust/wasm-bindgen output.
# This fixes "Only 1 table definition allowed in MVP" by enabling reference-types, etc.
RUN printf '#!/bin/sh\nexec /usr/bin/wasm-opt --enable-reference-types --enable-multi-value --enable-bulk-memory --enable-mutable-globals --enable-nontrapping-float-to-int "$@"\n' > /usr/local/bin/wasm-opt && \
    chmod +x /usr/local/bin/wasm-opt
ENV WASM_OPT_VERSION=system
ENV KEYCLOAK_REDIRECT_URI=http://localhost:3000/callback
ENV API_BASE_URL=http://localhost:3000
ENV KEYCLOAK_URL=http://keycloak.local:8081
ENV KEYCLOAK_REALM=fdx-realm
RUN trunk build --release

# Build backend release binary
WORKDIR /app
RUN cargo build -p openapi --release

# --- Runtime stage: minimal image with backend binary and static assets ---
FROM debian:bullseye-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl1.1 && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy backend binary
COPY --from=build /app/target/release/main /app/openapi

# Copy frontend static assets
COPY --from=build /app/frontend/dist /app/static
# Provide a favicon at root to satisfy /favicon.ico
COPY --from=build /app/frontend/assets/rust-logo-32x32.png /app/static/rust-logo-32x32.png
COPY --from=build /app/frontend/assets/favicon.ico /app/static/favicon.ico
COPY --from=build /app/frontend/assets/app.css /app/static/app.css

# Default environment
ENV PORT=3000
ENV STATIC_DIR=/app/static
ENV ASSETS_DIR=/app/static

EXPOSE 3000
CMD ["/app/openapi"]
