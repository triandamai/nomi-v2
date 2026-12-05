# syntax=docker/dockerfile:1

# Pinned: sqlx-postgres 0.7.4 doesn't compile on Rust 1.100 (rust-lang/rust#148922).
FROM rust:1.99-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY migrations ./migrations
RUN cargo build --release --bin nomi-orchestrator

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
	&& apt-get install -y --no-install-recommends ca-certificates fonts-dejavu-core fonts-inter fonts-ibm-plex fonts-ebgaramond chromium ffmpeg \
	&& rm -rf /var/lib/apt/lists/*
ENV CHROMIUM_PATH=/usr/bin/chromium FFMPEG_PATH=/usr/bin/ffmpeg
COPY --from=builder /app/target/release/nomi-orchestrator /usr/local/bin/nomi-orchestrator

# Runtime configuration (DATABASE_URL, JWT_SECRET, SETTINGS_ENCRYPTION_KEY,
# MQTT_BROKER_HOST, MQTT_BROKER_PORT, RUN_WORKER_INLINE) is supplied by the
# deployment environment, never baked into the image — see
# crates/nomi-app/src/bin/nomi-orchestrator.rs for the full list this binary reads.
EXPOSE 8080
CMD ["nomi-orchestrator"]
