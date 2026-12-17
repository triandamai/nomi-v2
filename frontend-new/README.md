# Nomi frontend (new)

The new Nomi web app, rebuilt from the pen.dev design system. It runs side by side with the
current app in `frontend/` and talks to the same backend API, unchanged.

## Run it

Node 22.12 or newer.

```sh
npm ci
npx playwright install chromium   # once, for the component tests
npm run dev                        # http://localhost:5175
```

## Check it

```sh
npm run check && npm run test:unit && npm run test:components && npm run build && npm run test:e2e
```

- `test:unit`: pure TypeScript, server code and the live-update relay, in Node.
- `test:components`: components in a real Chromium, with the app's CSS.
- `test:e2e`: the production server (`server.js`) in a real browser, against a stub backend.

## Run it in production

- **Cloudflare Workers (primary web & gallery edge deploy):** `npm run build:cf` builds the app with `@sveltejs/adapter-cloudflare` and wraps it with `cloudflare/proxy.js` (WebSocket relay, streaming uploads, site reports, one-click unsubscribe, and Vite scanner 404 filter) via `cloudflare/wrap-worker.mjs`. Deploy with `npm run deploy:cf:staging` / `npm run deploy:cf:prod` (and `npm run build:gallery` + `wrangler.gallery.jsonc` for the design-system gallery). See [../docs/cloudflare-deployment.md](../docs/cloudflare-deployment.md).
- **Node / Docker:** `npm run build`, then `node server.js` with `API_URL` (and `ORIGIN` behind a proxy) set; see [.env.example](.env.example). Or the Docker image: `docker build -t nomi-frontend-new .`

How to work in this folder (rules for every agent): see [../AGENTS.md](../AGENTS.md), which also
holds the backend boundary and Cloudflare Workers edge-compatibility rules: what the API lacks goes
in [BACKEND_TODO.md](BACKEND_TODO.md), never into `backend/` from here.
