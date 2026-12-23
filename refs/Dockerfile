FROM node:22-bookworm-slim AS builder
WORKDIR /repo
COPY frontend-new/tsconfig.json frontend-new/tsconfig.json
COPY frontend-new/src/app.css frontend-new/src/app.css
COPY frontend-new/src/lib frontend-new/src/lib
COPY refs/package.json refs/package-lock.json refs/.npmrc refs/
COPY refs/scripts refs/scripts
WORKDIR /repo/refs
RUN npm ci
COPY refs ./
RUN node scripts/link-ds.mjs && npm run build

FROM node:22-bookworm-slim AS runtime
WORKDIR /app
ENV NODE_ENV=production BODY_SIZE_LIMIT=16M
COPY refs/package.json refs/package-lock.json refs/.npmrc ./
RUN npm ci --omit=dev --ignore-scripts
COPY --from=builder /repo/refs/build ./build
COPY refs/migrations ./migrations
EXPOSE 3000
USER node
CMD ["node", "build/index.js"]
