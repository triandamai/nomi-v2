# syntax=docker/dockerfile:1
# Build from the repository root (the desk uses frontend-new's design system):
#   docker build -f desk/Dockerfile .
# desk/Dockerfile.dockerignore keeps the context to the desk and the design-system files.

FROM node:22-bookworm-slim AS builder
WORKDIR /repo
COPY frontend-new/tsconfig.json frontend-new/tsconfig.json
COPY frontend-new/src/app.css frontend-new/src/app.css
COPY frontend-new/src/lib/ds frontend-new/src/lib/ds
COPY desk/package.json desk/package-lock.json desk/.npmrc desk/
COPY desk/scripts desk/scripts
WORKDIR /repo/desk
RUN npm ci
COPY desk ./
RUN node scripts/link-ds.mjs && npm run build

FROM node:22-bookworm-slim AS runtime
WORKDIR /app
ENV NODE_ENV=production
ENV BODY_SIZE_LIMIT=10485760
COPY desk/package.json desk/package-lock.json desk/.npmrc ./
# Only the database driver is needed at runtime; the app is bundled into build/.
RUN npm ci --omit=dev --ignore-scripts
COPY --from=builder /repo/desk/build ./build
COPY desk/migrations ./migrations

# DATABASE_URL, ORIGIN and DESK_SETUP_TOKEN come from the deployment (see .env.example).
# PORT/HOST default to 3000/0.0.0.0. Migrations run on the first request.
EXPOSE 3000
USER node
CMD ["node", "build/index.js"]
