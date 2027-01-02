# Nomi App Router (`infra/cf-app-router`)

Cloudflare Workers for Platforms dispatch router for user-published Nomi apps (`https://<slug>.<apps_base_domain>` and verified custom domains).

## Architecture

- **Subdomain routing:** Extracts `<slug>` from `<slug>.<APPS_BASE_DOMAIN>` (configured in Admin → Configuration → Domains → `apps_base_domain`, e.g. `nomiapp.web.id`) and dispatches to `env.DISPATCHER.get(slug)`.
- **Custom domains:** Resolves `domain:<hostname>` in Workers KV (`APP_ROUTES`, `cacheTtl: 60`) to `{ slug }` and dispatches to the same User Worker. Pairs with Cloudflare for SaaS Custom Hostnames on the `APPS_BASE_DOMAIN` zone.
- **Cloud Run apps:** `app:<slug>` in `APP_ROUTES` may hold `{ origin: "https://…run.app" }`. The request is then forwarded there instead of dispatched to a User Worker, with the visitor's host in `x-forwarded-host`. Nomi writes these entries on publish and removes them with the project. Deploy this router before making Cloud Run the active provider.
- **Shared development previews:** `dev-<token>.<APPS_BASE_DOMAIN>` (and `dev-<token>-staging`) is forwarded to Nomi's API (`NOMI_API_ORIGIN`, `NOMI_STAGING_API_ORIGIN`), which shows the running sandbox or Nomi's own page when it's inactive. The address the visitor opened goes along in `x-nomi-opened-host`, because a proxy in front of the API may rewrite `x-forwarded-host`. Nomi writes the key the router shows it to `previews` / `previews-staging` in `APP_ROUTES` when someone shares a preview, so Admin needs the Cloudflare account, token and routes KV.
- **Apps still on Shipyard:** without a `DISPATCHER` binding, an address with no entry in `APP_ROUTES` goes on to wherever the zone's DNS points.
- **Instant offline toggle:** Checks `app:<slug>` in `APP_ROUTES` (`{ offline: true }`, `cacheTtl: 60`) before dispatching so `Take offline` takes effect globally within 60 seconds without deleting the app's Worker, Prod Relay, or Postgres data.
- **Sora static previews:** HTML decks and design previews stay on Shipyard VPS (`ShipyardStaticPublisher`) behind Cloudflare DNS orange-cloud CDN caching so they never accumulate per-revision Worker scripts.

## One-time Cloudflare Setup

1. **Only for apps on Workers for Platforms, create the Dispatch Namespace** and add `"dispatch_namespaces": [{ "binding": "DISPATCHER", "namespace": "nomi-apps-prod" }]` to `wrangler.jsonc`:
   ```bash
   npx wrangler dispatch-namespace create nomi-apps-prod
   ```
2. **Create the `APP_ROUTES` KV Namespace:**
   ```bash
   npx wrangler kv namespace create APP_ROUTES
   ```
   Copy the returned `id` into `wrangler.jsonc` (`kv_namespaces[0].id`).
3. **Configure DNS & Routes on your Cloudflare Zone (`nomiapp.web.id`):**
   - Keep the proxied `*` record on Shipyard while apps still run there. Otherwise add proxied DNS records:
     - `*` → `AAAA` `100::` (Proxied)
     - `fallback` → `AAAA` `100::` (Proxied, used as Cloudflare for SaaS Fallback Origin `fallback.nomiapp.web.id`)
   - Add Worker Routes pointing to `nomi-app-router`:
     - `*.nomiapp.web.id/*`
     - `*/*` (or enable Cloudflare for SaaS Fallback Origin `fallback.nomiapp.web.id` so verified custom hostnames route into `nomi-app-router`)
4. **Deploy the router.** Every production release does this (`.github/workflows/deploy-router.yml`) and
   checks that it answers. Its token needs Workers Scripts, Workers Routes on the zone and Workers KV.
   Production and staging share it. By hand:
   ```bash
   cd infra/cf-app-router
   npm test
   npm run deploy
   ```
5. **Save settings in Nomi Admin → Configuration:**
   - **Domains → `apps_base_domain`:** `nomiapp.web.id`
   - **Cloudflare Hosting (`hosting`):** `provider = cloudflare`, `account_id`, `api_token`, `dispatch_namespace = nomi-apps-prod`, `kv_namespace_id`, and optional `zone_id` (for automatic Cloudflare for SaaS custom domain TLS).
