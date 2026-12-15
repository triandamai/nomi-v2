# Nomi — Agent Rules

- **Single PR into staging:** Branch from and target `origin/$(.github/scripts/pr-base.sh)`. Keep related work in one PR rather than stacked feature-branch PRs.
- **Push flow:** When asked to push, commit, push, and immediately open or update the PR.
- **Green CI:** Diagnose and fix every failing CI check at its root cause and watch until green.
- **No AI attribution:** Write Conventional Commits as a human author. Never credit an AI tool or model in commits, PRs, comments, tags, or release notes.
- **Test-first:** Write or update a failing test first, implement the minimal fix, and never report a check as passing without running it.

## Design Engineering (Code-First)

- **Code is the source of truth:** Build UI directly with `$lib/ui/` (`frontend-new/src/lib/ui/INDEX.md`) and verify visually in `/ds` and the live app. Static design files (Figma / `.pen`) are exploration only — code wins.
- **User stories first:** Before changing a page, read its story in `docs/ux/INDEX.md` → `docs/ux/flows/<ID>-<slug>.md`, and update it in the same PR. A new page needs a new story: `node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>`. Status follows production: `proposed` → `designed` (in `/redesign`) → `building` → `shipped` (live on `$lib/ui` with an e2e); `uxFlowLint.test.ts` enforces it.
- **Reuse first, Rule of Two:** Read `frontend-new/src/lib/ui/INDEX.md` before writing UI, then look for a twin in `$lib/ds/` and port it instead of writing a new one. Single-use components live beside their route; promote to `$lib/ui/` only when a second story needs them, and name those stories in the PR.
- **One-way layers & closed props:** `tokens.css` → `primitives/` → `blocks/` → `shells/` → `routes`. Keep `$lib/ui/` presentational (no `$app/*`, `$lib/server/*`, or `fetch()`). Use closed TypeScript unions only (no boolean look flags); `class` is for external placement only.
- **5 mandatory states & 3 viewports:** Every user-facing screen ships **Empty, Loading, Error, Populated, Mobile** and is checked at **Desktop (`1280×800`)**, **Tablet (`820×1180`)**, and **Mobile (`390×844` / `320px` reflow)** in **Dark & Light** modes.
- **Mechanical gates (Edit → Lint → Visual QA):** Before pushing UI changes, run `cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/` and `npx svelte-check --tsconfig ./tsconfig.json`. Zero code comments, zero raw hex in `<style>`, zero `transition: all`, zero AI attribution.
- **Interface craft:** Read `.claude/skills/nomi-interface-craft/SKILL.md` before building a screen, form, transition or flow. It holds what we learned from every Interfaces issue, mapped onto `--nv-*` tokens and Svelte 5: when not to animate, motion tokens, multi-step flows, sheets, gates and forms.
- **Report what you saw:** After a visual change, screenshot it at 390 and 1280 wide and look. List what you saw running and what you did not; anything unseen is "unverified".
- **Bundled skills & playbook:** The design skills (`design-system`, `nomi-interface-craft` and 19 `interfaces.dev` skills) are pre-bundled in `.agents/skills/` and `.claude/skills/`. Full zero-to-PR workflow: [docs/design-engineering-guide.md](docs/design-engineering-guide.md).
## Backend boundary for `frontend-new`

- A branch that starts in `frontend-new/` edits only `frontend-new/**` and `.github/workflows/frontend-new.yml`. The backend is read, never changed — not even when the API lacks what a designed flow needs.
- Record the missing piece in `frontend-new/BACKEND_TODO.md` in that file's entry format, leave the step out of the UI, and never stub or fake it.
- The backend code owner (`.github/CODEOWNERS`) is the one exception: they make the change, delete the entry, and put the `backend-from-frontend` label on the PR.
- CI fails a PR that changes `frontend-new/**` and `backend/**` without that label.

## Cloudflare Workers frontend infra (`frontend-new`, `desk`, `gallery`)

- **Cloudflare-only web deploys:** `frontend-new/`, `desk/`, and the design-system `gallery` deploy exclusively to **Cloudflare Workers + Static Assets** via `DEPLOY_TARGET=cloudflare` (`npm run build:cf` / `npm run build:gallery`). Tag-driven deploys live directly inside `.github/workflows/staging.yml` (`v*.*.*-staging*`), `.github/workflows/release.yml` (`v*.*.*`), and `.github/workflows/desk-release.yml` (`desk-v*.*.*`): `nomi-web[-staging]` (`frontend-new/wrangler.jsonc`, Workers Paid), `nomi-gallery[-staging]` (`frontend-new/wrangler.gallery.jsonc`), and `nomi-desk[-staging]` (`desk/wrangler.jsonc`). Legacy `frontend/` is retired from CI and deployment; default `npm run build` (`@sveltejs/adapter-node`) remains only for local Playwright E2E against `server.js`. Full runbook: [docs/cloudflare-deployment.md](docs/cloudflare-deployment.md).
- **Keep server code Workers-compatible:** Never read bundled assets with runtime `node:fs` in `frontend-new/` or `desk/` (use build-time Vite `import.meta.glob` as in `desk/src/lib/server/db.ts`, or pure-JS libraries like `pdf-lib` in `frontend-new/src/lib/server/legalPdf.ts`). In `desk/`, all Postgres queries must stay inside the per-request `AsyncLocalStorage` connection scope (`runWithRequestDb` in `desk/src/hooks.server.ts`) — never share a `postgres()` pool across Worker requests.
- **Worker proxy wrapper & `main` rule:** Never point `frontend-new/wrangler.jsonc`'s `main` directly at a tracked source file (`@sveltejs/adapter-cloudflare` overwrites `main`). `npm run build:cf` runs `frontend-new/cloudflare/wrap-worker.mjs` to wrap `.svelte-kit/cloudflare/worker-entry.js` with `frontend-new/cloudflare/proxy.js`. Whenever you add or change a WebSocket or raw streaming route in `frontend-new/server.js`, mirror it in `frontend-new/cloudflare/proxy.js`, `frontend-new/cloudflare/proxy.test.js`, and `assets.run_worker_first` in `frontend-new/wrangler.jsonc`.
- **Non-blocking SSR across remote API:** Because the frontend Workers and backend API run separately, never block page open on uncached or unbounded backend calls. Route public status checks (`getMaintenance`, `getPlatformStatus`, `offerGoogle`) through `frontend-new/src/lib/server/publicCache.ts` (edge TTL + SWR + 1.5s timeout), keep SSR `GET` timeouts in `apiFetch`, avoid sequential `await event.parent()` waterfalls (stream secondary page data like `/(app)/+page.server.ts` does), and keep `"placement": { "mode": "smart" }` enabled in both `wrangler.jsonc` files.
- **Verification:** After editing server code, proxy routes, or adapters, verify `npm run build:cf` (plus `npx vitest run --project unit cloudflare/proxy.test.js` in `frontend-new/`) alongside `npm run check`, unit tests, and default `npm run build`.

## Portal board tracking (mandatory)

Every non-trivial task is a card on the Nomi Portal board (MCP server `nomi-portal`, `<portal>/api/mcp`; setup in Portal → Settings → Agents & MCP).

1. **Before writing code**, call `nomi_start_task` with a short title and the current branch. Portal picks up the matching card itself, so don't create one by hand. If it answers `needsChoice`, call it again with the right `issueKey`, or with `createNew: true` for genuinely new work.
2. **Branch and PR:** use the branch it returns (`feat/kan-62-…`) and put `Closes KAN-62` in the PR body.
3. **After opening the PR**, call `nomi_link_pr`; the card moves to Review. On merge, the GitHub webhook moves it to Done.
4. **Work without a PR** is closed with `nomi_complete_task`.
5. **Handing a card to a teammate** is `nomi_assign_task` with their name or email; pass `status: todo` when nobody has started it.

No MCP client? Use `scripts/nomi-task.sh` with `NOMI_PORTAL_URL` and `NOMI_PORTAL_TOKEN`.
