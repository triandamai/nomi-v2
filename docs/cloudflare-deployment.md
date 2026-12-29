# Deploying `frontend-new` and `gallery` to Cloudflare Workers

`frontend-new` and the design-system `gallery` deploy to **Cloudflare Workers + Static Assets** while keeping the existing Node build for local Playwright E2E (`DEPLOY_TARGET=cloudflare` switches the SvelteKit adapter at build time). Internal portal `desk` deploys to **Shipyard** via Docker (`desk/Dockerfile` in [desk-release.yml](../.github/workflows/desk-release.yml)) so it connects directly to the VPS Postgres database.

| App | Directory | Wrangler config | Staging Worker | Production Worker |
|---|---|---|---|---|
| Main web app (`frontend-new`) | `frontend-new/` | `frontend-new/wrangler.jsonc` | `nomi-web-staging` | `nomi-web` |
| Design system gallery | `frontend-new/` | `frontend-new/wrangler.gallery.jsonc` | None | `nomi-gallery` |

---

## 1. Create a Cloudflare API Token

1. Open **Cloudflare Dashboard → My Profile → API Tokens → Create Token**.
2. Start from the **Edit Cloudflare Workers** template and verify permissions include:
   - `Account → Workers Scripts: Edit`
   - `Account → Account Settings: Read`
   - `Zone → Workers Routes: Edit` (only needed if attaching custom domains via Wrangler)
3. Copy your **Account ID** (found on the right sidebar of **Workers & Pages**) and the **API Token**.

---

## 2. Configure Runtime Secrets & Environment Variables

Run these once per environment (`staging` and `production`). First authenticate locally:

```bash
npx --yes wrangler@4.151.1 login
```

### A. `frontend-new` (`nomi-web` / `nomi-web-staging`)

`API_URL` must be reachable from Cloudflare's edge (a public HTTPS backend URL or a Cloudflare Tunnel).

```bash
cd frontend-new

# Staging
npx --yes wrangler@4.151.1 secret put API_URL --env staging
npx --yes wrangler@4.151.1 secret put PUBLIC_TURNSTILE_SITE_KEY --env staging # optional

# Production
npx --yes wrangler@4.151.1 secret put API_URL --env production
npx --yes wrangler@4.151.1 secret put PUBLIC_TURNSTILE_SITE_KEY --env production # optional
```

> Update `PUBLIC_APP_HOST` and `PUBLIC_LANDING_HOST` in `frontend-new/wrangler.jsonc` if your staging or production hostnames differ.

### B. `gallery` (`nomi-gallery`, production only)

The design-system gallery is 100% static assets with a root `/` → `/design-system` redirect Worker — no secrets needed.

---

## 3. First Manual Deploy (Verify Everything Works)

```bash
# 1. Deploy frontend-new
cd frontend-new
npm ci
DEPLOY_TARGET=cloudflare npm run build:cf
npx --yes wrangler@4.151.1 deploy --env staging

# 2. Deploy gallery
npm run build:gallery
npx --yes wrangler@4.151.1 deploy -c wrangler.gallery.jsonc --env production
```

For `frontend-new`, replace `--env staging` with `--env production` once verified. The gallery has no staging site.

---

## 4. Attach Custom Domains in Cloudflare

In **Cloudflare Dashboard → Workers & Pages → `<worker>` → Settings → Domains & Routes → Add → Custom Domain**:

- `nomi-web`: `app.nomi.build` and `nomi.build` (staging: `app-staging.nomi.build`, `staging.nomi.build`)
- `nomi-gallery`: `ds.nomi.build`

Cloudflare automatically provisions DNS records and TLS certificates for custom domains on zones in the same account.

### Preview hosts

Private workspaces (Fly Sprites) are previewed at a host per project, `<project id without dashes><PREVIEW_HOST_SUFFIX>`, served by `nomi-web`. Set up once per environment:

1. **DNS:** a proxied wildcard record `*` (`AAAA` to `100::`) on the zone. Records that already exist keep winning over it.
2. **Route:** on the zone, **Workers Routes → Add route** `*-preview.nomi.build/*` (staging: `*-preview-staging.nomi.build/*` on `nomi-web-staging`).
3. **Variable:** `PREVIEW_HOST_SUFFIX` is set per environment in `frontend-new/wrangler.jsonc` (`-preview.nomi.build`, staging `-preview-staging.nomi.build`), so a release sets it. Have the DNS record and the route in place first: once it is deployed, previews use these hosts.

Keep the project id and the suffix in one label (`<id>-preview`, not `<id>.preview`), so the zone's own certificate covers it.

A preview runs code people and Koda wrote. On the app's own domain that code can set cookies for the whole of `nomi.build`, though it can't read Nomi's. A separate domain for previews rules that out, but browsers then treat the framed app's own cookies as third-party, so signing in inside a preview may only work once it is opened in its own tab.

---

## 5. Enable the GitHub Actions Pipeline

Add the following under **GitHub Repo → Settings → Secrets and variables → Actions**:

**Repository Secrets:**
- `CLOUDFLARE_API_TOKEN`
- `CLOUDFLARE_ACCOUNT_ID`

### How tag-driven deploys work
Cloudflare Workers deployment is integrated directly into Nomi's tag-driven release workflows (cut from Desk Releases):
- `v*.*.*-staging*` ([staging.yml](../.github/workflows/staging.yml)) → deploys backend (Shipyard), then `frontend-new` (`nomi-web-staging`, with baked `RELEASE_NOTES`) to Cloudflare Workers
- `v*.*.*` / `.patchN` / `.hotfixN` ([release.yml](../.github/workflows/release.yml)) → deploys backend (Shipyard), then `frontend-new` (`nomi-web`, with baked `RELEASE_NOTES`) + `gallery` (`nomi-gallery`) + `refs` (`nomi-refs`) to Cloudflare Workers
- `refs-v*.*.*` ([refs-release.yml](../.github/workflows/refs-release.yml)) → deploys only `refs` (`nomi-refs-production`, `refs.nomi.build`). Production only. The Worker's own secrets must be set once first: [refs/README.md](../refs/README.md#put-it-online)
- `gallery-v*.*.*` ([gallery-release.yml](../.github/workflows/gallery-release.yml)) → deploys only `gallery` (`nomi-gallery`). Production only
- `desk-v*.*.*` ([desk-release.yml](../.github/workflows/desk-release.yml)) → builds and pushes `desk/Dockerfile` to Shipyard and triggers the Shipyard deploy webhook (`SHIPYARD_DESK_DEPLOY_HOOK`)

---

## Notes & Limits
- **Cloudflare Plan:** `gallery` (0.3 KiB gzip Worker + static assets) fits on the Workers Free tier (3 MiB gzip limit). `frontend-new` (~5 MiB gzip) requires **Workers Paid (\$5/mo, 10 MiB compressed limit)**.
- **Smart Placement:** Enabled (`"placement": { "mode": "smart" }`) in `frontend-new/wrangler.jsonc` so Cloudflare executes Workers near `API_URL`.
- **Non-blocking SSR & Edge SWR Cache (`frontend-new`):** Public status/config reads (`getMaintenance`, `getPlatformStatus`, `offerGoogle`) run through `frontend-new/src/lib/server/publicCache.ts` (30–60s in-isolate TTL + stale-while-revalidate + 1.5s timeout), `apiFetch` enforces a 4s timeout on SSR `GET`/`HEAD` calls (5s on `/api/auth/refresh`, 2s on `POST /api/devices`), and Home (`/(app)/+page.server.ts`) streams projects & models instead of blocking initial HTML paint.
- **WebSockets & Scanner Filtering (`frontend-new`):** Handled natively by `frontend-new/cloudflare/proxy.js` (wrapped onto the SvelteKit Worker by `cloudflare/wrap-worker.mjs`) using Cloudflare's `WebSocketPair` with automatic `401` token refresh against `API_URL`, plus an early quiet `404` for `/@id/`, `/@fs/`, and `/@vite/` exploit probes before waking SvelteKit.
- **Uploads (`frontend-new`):** Streamed straight to `API_URL` without buffering through SvelteKit; note Cloudflare Workers' request body limit (100 MB on Free/Pro plans, above Nomi's 50 MB attachment cap).
- **Legal PDFs (`frontend-new`):** Rendered with pure-JS `pdf-lib` (no filesystem font reads).

## Rules for Contributors & Agents
1. **Never point `frontend-new/wrangler.jsonc`'s `main` at a tracked source file:** `@sveltejs/adapter-cloudflare` overwrites `main` during `vite build`. Always keep `"main": ".svelte-kit/cloudflare/worker-entry.js"` and let `cloudflare/wrap-worker.mjs` wrap it with `cloudflare/proxy.js`.
2. **Keep `server.js` and `cloudflare/proxy.js` in sync:** Any new raw proxy or WebSocket route added to `frontend-new/server.js` must also be added to `frontend-new/cloudflare/proxy.js`, `frontend-new/cloudflare/proxy.test.js`, and `assets.run_worker_first` in `frontend-new/wrangler.jsonc`.
3. **Stay edge-compatible:** Avoid runtime `node:fs` reads of bundled files in `frontend-new/` and `desk/`, and keep all `desk/` DB access inside `runWithRequestDb` (no global shared sockets across Worker requests).
4. **Verify both adapters:** Run `npm run build:cf` and `npm run build` before pushing server or adapter changes.
