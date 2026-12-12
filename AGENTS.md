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
- **Bundled skills & playbook:** All 20 design skills (`design-system` + 19 `interfaces.dev` skills) are pre-bundled in `.agents/skills/` and `.claude/skills/`. Full zero-to-PR workflow: [docs/design-engineering-guide.md](docs/design-engineering-guide.md).
## Backend boundary for `frontend-new`

- A branch that starts in `frontend-new/` edits only `frontend-new/**` and `.github/workflows/frontend-new.yml`. The backend is read, never changed — not even when the API lacks what a designed flow needs.
- Record the missing piece in `frontend-new/BACKEND_TODO.md` in that file's entry format, leave the step out of the UI, and never stub or fake it.
- The backend code owner (`.github/CODEOWNERS`) is the one exception: they make the change, delete the entry, and put the `backend-from-frontend` label on the PR.
- CI fails a PR that changes `frontend-new/**` and `backend/**` without that label.

## Portal board tracking (mandatory)

Every non-trivial task is a card on the Nomi Portal board (MCP server `nomi-portal`, `<portal>/api/mcp`; setup in Portal → Settings → Agents & MCP).

1. **Before writing code**, call `nomi_start_task` with a short title and the current branch. Portal picks up the matching card itself, so don't create one by hand. If it answers `needsChoice`, call it again with the right `issueKey`, or with `createNew: true` for genuinely new work.
2. **Branch and PR:** use the branch it returns (`feat/kan-62-…`) and put `Closes KAN-62` in the PR body.
3. **After opening the PR**, call `nomi_link_pr`; the card moves to Review. On merge, the GitHub webhook moves it to Done.
4. **Work without a PR** is closed with `nomi_complete_task`.

No MCP client? Use `scripts/nomi-task.sh` with `NOMI_PORTAL_URL` and `NOMI_PORTAL_TOKEN`.
