# syntax=docker/dockerfile:1
# Nomi's render service. Build from the repository root (the tests use the backend's deck runtime):
#   docker build -f render/Dockerfile .                  the service
#   docker build -f render/Dockerfile --target test .    the service with its tests, run inside it
#
# The image holds everything a job needs, so a job needs no network: Rust and cargo-fframes with a
# warm `nomi-video` project (its crates vendored and built once, so a video compiles only its own
# crate), and Chromium for decks. The service runs as root so it can run every job as the
# unprivileged `job` user and clear up after it; see src/run.js.

FROM node:22-bookworm-slim AS node

# Ubuntu 22.04, not Debian: fframes links a prebuilt ffmpeg that was built there, against its x264
# (ABI 163, `libx264-163`); Debian bookworm ships 164, and the link fails on `x264_encoder_open_163`.
FROM ubuntu:22.04 AS service
ENV DEBIAN_FRONTEND=noninteractive
# What fframes' ffmpeg links (its install notes for Debian/Ubuntu), and pkill for clearing up jobs.
RUN apt-get update \
	&& apt-get install -y --no-install-recommends ca-certificates curl build-essential yasm nasm ffmpeg libx264-dev libx265-dev \
		libopus-dev libclang-dev clang ninja-build libvpx-dev libasound2-dev pkg-config procps fonts-dejavu-core \
	&& rm -rf /var/lib/apt/lists/*
ARG RUST_VERSION=1.100.0
ENV CARGO_HOME=/usr/local/cargo RUSTUP_HOME=/usr/local/rustup PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal --default-toolchain ${RUST_VERSION}
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

# The warm video project. `cargo vendor` writes the source replacement into .cargo/config.toml, so
# every build of a copy reads the crates from /opt/fframes/vendor and nothing from the network.
ARG FFRAMES_VERSION=1.4.2
RUN cargo install --locked cargo-fframes@${FFRAMES_VERSION}
WORKDIR /opt/fframes
RUN cargo fframes new nomi-video --backend cpu --format landscape --fps 30 --yes
WORKDIR /opt/fframes/nomi-video
RUN mkdir .cargo && cargo vendor /opt/fframes/vendor > .cargo/config.toml \
	&& cargo build --release --offline \
	&& ./target/release/nomi-video render -o /tmp/warm.mp4 && rm /tmp/warm.mp4 \
	&& chmod -R a+rX /opt/fframes /usr/local/cargo /usr/local/rustup

WORKDIR /app
COPY render/package.json render/package-lock.json ./
RUN npm ci --omit=dev \
	&& PLAYWRIGHT_BROWSERS_PATH=/opt/ms-playwright npx playwright-core install --with-deps chromium \
	&& chmod -R a+rX /opt/ms-playwright
COPY render/src ./src

# Jobs run as `job`; each gets its own folder under /jobs, which `job` can enter but not list.
RUN useradd --system --uid 10001 --user-group --home-dir /nonexistent --shell /usr/sbin/nologin job \
	&& mkdir -m 0711 /jobs
ENV NODE_ENV=production \
	PORT=3000 \
	JOBS_DIR=/jobs \
	JOB_UID=10001 \
	JOB_GID=10001 \
	JOB_PATH=/usr/local/cargo/bin:/usr/local/bin:/usr/bin:/bin \
	JOB_RUSTUP_HOME=/usr/local/rustup \
	FFRAMES_WARM=/opt/fframes/nomi-video \
	PLAYWRIGHT_BROWSERS_PATH=/opt/ms-playwright \
	CHROMIUM_NO_SANDBOX=1
# RENDER_TOKEN comes from the deployment. The service needs no outbound network: block it.
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s CMD node -e "fetch('http://127.0.0.1:3000/health').then(r=>process.exit(r.ok?0:1),()=>process.exit(1))"
CMD ["node", "src/server.js"]

FROM service AS test
# The service stage sets NODE_ENV=production, which would leave the dev dependencies out.
RUN npm ci --include=dev
COPY render/test ./test
COPY backend/crates/nomi-agent-core/assets/deck-runtime/html-ppt /opt/deck-runtime
ENV DECK_RUNTIME_DIR=/opt/deck-runtime/ NODE_ENV=test
CMD ["npm", "test"]
