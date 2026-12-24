# syntax=docker/dockerfile:1

# Pinned: sqlx-postgres 0.7.4 doesn't compile on Rust 1.100 (rust-lang/rust#148922).
FROM rust:1.99-bookworm AS builder
RUN apt-get update \
	&& apt-get install -y --no-install-recommends lld \
	&& rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/crates ./crates
COPY backend/migrations ./migrations
COPY scaffolds ./scaffolds
RUN --mount=type=cache,id=nomi-cargo-registry,target=/usr/local/cargo/registry \
	--mount=type=cache,id=nomi-cargo-git,target=/usr/local/cargo/git \
	--mount=type=cache,id=nomi-backend-target,target=/app/target \
	RUSTFLAGS="-C link-arg=-fuse-ld=lld" cargo build --release --bin nomi-orchestrator --bin worker \
	&& cp /app/target/release/nomi-orchestrator /app/target/release/worker /usr/local/bin/

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
	&& apt-get install -y --no-install-recommends ca-certificates fonts-dejavu-core chromium ffmpeg \
	&& rm -rf /var/lib/apt/lists/*
ENV CHROMIUM_PATH=/usr/bin/chromium FFMPEG_PATH=/usr/bin/ffmpeg
COPY --from=builder /usr/local/bin/nomi-orchestrator /usr/local/bin/worker /usr/local/bin/

# Runtime configuration (DATABASE_URL, JWT_SECRET, SETTINGS_ENCRYPTION_KEY,
# MQTT_BROKER_HOST, MQTT_BROKER_PORT, RUN_WORKER_INLINE) is supplied by the
# deployment environment, never baked into the image — see
# crates/nomi-app/src/bin/nomi-orchestrator.rs for the full list this binary reads.
# A web server runs the default command with RUN_WORKER_INLINE=false; an agent server runs `worker`.
EXPOSE 8080
CMD ["nomi-orchestrator"]
