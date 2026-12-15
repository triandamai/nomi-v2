# Deploying `frontend-new`, `desk`, and `gallery` to Cloudflare Workers

All three web frontends deploy to **Cloudflare Workers + Static Assets** while keeping the existing Node/Docker builds untouched (`DEPLOY_TARGET=cloudflare` switches the SvelteKit adapter at build time).

| App | Directory | Wrangler config | Staging Worker | Production Worker |
|---|---|---|---|---|
| Main web app (`frontend-new`) | `frontend-new/` | `frontend-new/wrangler.jsonc` | `nomi-web-staging` | `nomi-web` |
| Internal portal (`desk`) | `desk/` | `desk/wrangler.jsonc` | `nomi-desk-staging` | `nomi-desk` |
| Design system gallery | `frontend-new/` | `frontend-new/wrangler.gallery.jsonc` | `nomi-gallery-staging` | `nomi-gallery` |

---

## 1. Create a Cloudflare API Token

1. Open **Cloudflare Dashboard → My Profile → API Tokens → Create Token**.
2. Start from the **Edit Cloudflare Workers** template and verify permissions include:
   - `Account → Workers Scripts: Edit`
   - `Account → Account Settings: Read`
   - `Zone → Workers Routes: Edit` (only needed if attaching custom domains via Wrangler)
   - `Account → Hyperdrive: Edit` (only needed if managing Hyperdrive via CLI)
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

### B. `desk` (`nomi-desk` / `nomi-desk-staging`)

`desk` connects to Postgres. On Cloudflare Workers, **Cloudflare Hyperdrive** is recommended for connection pooling and low latency (direct `DATABASE_URL` also works over Workers TCP sockets).

**Option 1 (Recommended): Hyperdrive**

```bash
# Staging
npx --yes wrangler@4.151.1 hyperdrive create nomi-desk-staging-db \
  --connection-string="postgres://user:pass@host:5432/nomi_desk_staging"

# Production
npx --yes wrangler@4.151.1 hyperdrive create nomi-desk-db \
  --connection-string="postgres://user:pass@host:5432/nomi_desk"
```

Save the returned Hyperdrive IDs into GitHub repository variables (`STAGING_CF_DESK_HYPERDRIVE_ID` and `CF_DESK_HYPERDRIVE_ID`), or uncomment the `hyperdrive` block in `desk/wrangler.jsonc`.

**Option 2: Direct `DATABASE_URL` secret (no Hyperdrive)**

```bash
cd desk
npx --yes wrangler@4.151.1 secret put DATABASE_URL --env staging
npx --yes wrangler@4.151.1 secret put DATABASE_URL --env production
```

**Other `desk` secrets (as needed for your setup):**

```bash
cd desk
for key in DESK_SETUP_TOKEN DESK_DEFAULT_PASSWORD DESK_BRAIN_TOKEN DESK_GITHUB_TOKEN DESK_GITHUB_WEBHOOK_SECRET NOMI_API_URL NOMI_SUPPORT_KEY GOOGLE_CLIENT_ID GOOGLE_CLIENT_SECRET DESK_TOKEN_SECRET VAPID_PUBLIC_KEY VAPID_PRIVATE_KEY VAPID_SUBJECT; do
  echo "Set $key with: npx --yes wrangler@4.151.1 secret put $key --env production"
done
```

### C. `gallery` (`nomi-gallery` / `nomi-gallery-staging`)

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
npx --yes wrangler@4.151.1 deploy -c wrangler.gallery.jsonc --env staging

# 3. Deploy desk
cd ../desk
npm ci
DEPLOY_TARGET=cloudflare npm run build:cf
npx --yes wrangler@4.151.1 deploy --env staging
```

Replace `--env staging` with `--env production` once verified.

---

## 4. Attach Custom Domains in Cloudflare

In **Cloudflare Dashboard → Workers & Pages → `<worker>` → Settings → Domains & Routes → Add → Custom Domain**:

- `nomi-web`: `app.nomi.build` and `nomi.build` (staging: `app-staging.nomi.build`, `staging.nomi.build`)
- `nomi-desk`: `desk.nomi.build` (staging: `desk-staging.nomi.build`)
- `nomi-gallery`: `ds.nomi.build` (staging: `ds-staging.nomi.build`)

Cloudflare automatically provisions DNS records and TLS certificates for custom domains on zones in the same account.

---

## 5. Enable the GitHub Actions Pipeline

Add the following under **GitHub Repo → Settings → Secrets and variables → Actions**:

**Repository Secrets:**
- `CLOUDFLARE_API_TOKEN`
- `CLOUDFLARE_ACCOUNT_ID`

**Repository Variables (optional — only if using Hyperdrive for `desk`):**
- `STAGING_CF_DESK_HYPERDRIVE_ID`
- `CF_DESK_HYPERDRIVE_ID`

### How tag-driven deploys work
Cloudflare Workers deployment is integrated directly into Nomi's tag-driven release workflows (cut from Desk Releases):
- `v*.*.*-staging*` ([staging.yml](../.github/workflows/staging.yml)) → deploys backend (Shipyard), then `frontend-new` (`nomi-web-staging`, with baked `RELEASE_NOTES`) + `gallery` (`nomi-gallery-staging`) to Cloudflare Workers
- `v*.*.*` / `.patchN` / `.hotfixN` ([release.yml](../.github/workflows/release.yml)) → deploys backend (Shipyard), then `frontend-new` (`nomi-web`, with baked `RELEASE_NOTES`) + `gallery` (`nomi-gallery`) to Cloudflare Workers
- `desk-v*.*.*-staging*` ([desk-release.yml](../.github/workflows/desk-release.yml)) → deploys `desk` (`nomi-desk-staging`) to Cloudflare Workers
- `desk-v*.*.*` / `.patchN` / `.hotfixN` ([desk-release.yml](../.github/workflows/desk-release.yml)) → deploys `desk` (`nomi-desk`) to Cloudflare Workers

---

## Notes & Limits
- **Cloudflare Plan:** `desk` (~650 KiB gzip) and `gallery` (0.3 KiB gzip Worker + static assets) fit on the Workers Free tier (3 MiB gzip limit). `frontend-new` (~5 MiB gzip) requires **Workers Paid (\$5/mo, 10 MiB compressed limit)**.
- **Smart Placement:** Enabled (`"placement": { "mode": "smart" }`) in both `frontend-new/wrangler.jsonc` and `desk/wrangler.jsonc` so Cloudflare executes Workers near `API_URL` and Postgres.
- **Non-blocking SSR & Edge SWR Cache (`frontend-new`):** Public status/config reads (`getMaintenance`, `getPlatformStatus`, `offerGoogle`) run through `frontend-new/src/lib/server/publicCache.ts` (30–60s in-isolate TTL + stale-while-revalidate + 1.5s timeout), `apiFetch` enforces a 4s timeout on SSR `GET`/`HEAD` calls (5s on `/api/auth/refresh`, 2s on `POST /api/devices`), and Home (`/(app)/+page.server.ts`) streams projects & models instead of blocking initial HTML paint.
- **WebSockets & Scanner Filtering (`frontend-new`):** Handled natively by `frontend-new/cloudflare/proxy.js` (wrapped onto the SvelteKit Worker by `cloudflare/wrap-worker.mjs`) using Cloudflare's `WebSocketPair` with automatic `401` token refresh against `API_URL`, plus an early quiet `404` for `/@id/`, `/@fs/`, and `/@vite/` exploit probes before waking SvelteKit.
- **Uploads (`frontend-new`):** Streamed straight to `API_URL` without buffering through SvelteKit; note Cloudflare Workers' request body limit (100 MB on Free/Pro plans, above Nomi's 50 MB attachment cap).
- **Legal PDFs (`frontend-new`):** Rendered with pure-JS `pdf-lib` (no filesystem font reads).
- **Database migrations (`desk`):** Bundled at build time via Vite `import.meta.glob` and guarded per isolate + Postgres advisory lock; each Worker request uses an isolated connection scoped via `AsyncLocalStorage` (`runWithRequestDb`) and closed via `waitUntil`.

## Rules for Contributors & Agents
1. **Never point `frontend-new/wrangler.jsonc`'s `main` at a tracked source file:** `@sveltejs/adapter-cloudflare` overwrites `main` during `vite build`. Always keep `"main": ".svelte-kit/cloudflare/worker-entry.js"` and let `cloudflare/wrap-worker.mjs` wrap it with `cloudflare/proxy.js`.
2. **Keep `server.js` and `cloudflare/proxy.js` in sync:** Any new raw proxy or WebSocket route added to `frontend-new/server.js` must also be added to `frontend-new/cloudflare/proxy.js`, `frontend-new/cloudflare/proxy.test.js`, and `assets.run_worker_first` in `frontend-new/wrangler.jsonc`.
3. **Stay edge-compatible:** Avoid runtime `node:fs` reads of bundled files in `frontend-new/` and `desk/`, and keep all `desk/` DB access inside `runWithRequestDb` (no global shared sockets across Worker requests).
4. **Verify both adapters:** Run `npm run build:cf` and `npm run build` before pushing server or adapter changes.
