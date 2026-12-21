# BUILD-06 — Inspect data, secrets and health

- **Status:** `shipped`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_database.rs`, `project_database_edit.rs`, `project_secrets.rs`, `project_relay.rs`, `project_usage.rs`
- **Preview:** `/redesign?view=build&tool=database`
- **Flow:** `docs/ux/flows/BUILD-06-data-and-ops.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a builder with a stateful app, I want to see and edit database tables, manage secrets and check health, so that I can run the app without a terminal.

## Acceptance
- Development and Production data are clearly separated with a `Segmented` environment switch.
- Database opens inline inside the Workspace Stage with five sections: **Tables**, **SQL Editor**, **Files** (storage buckets), **Functions** (edge functions), and **Auth** (methods, OIDC, secrets warning, API URL/anon key).
- Tables show row counts (`tabular-nums`), open into a scrollable editable grid inside `data-nv-scroll`, and toggle to Schema & RLS columns/policies when Relay-backed.
- SQL Editor runs SQL against the selected environment (`⌘Enter` / `Ctrl+Enter`) and displays execution time, affected rows, or plain error guidance.
- Secrets are masked; adding one names the target environment clearly.

## Happy path
1. Open **Database** from the `256px` sidebar (or mobile Tools bottom sheet) inside `AppShell.svelte`; pick **Development** or **Production**.
2. Use the Database sub-menu to browse **Tables** (Data grid or Schema & RLS), run a query in **SQL Editor**, check **Files** buckets, inspect deployed **Functions**, and copy **Auth** / API connection details.
3. Open **Secrets** (or follow the missing-secrets shortcut from Auth) to add or remove a masked key.
4. Open **Monitor** (`APPS-04`) to check live traffic, uptime, and error rates over `1h`, `24h`, or `7d`.

## States
| State | Behaviour |
|---|---|
| **Empty** | Apps without a database show `StateBanner` (`empty`) ("This project does not use a database yet…"), plus per-section empty states for storage buckets, edge functions, and sign-in methods (or Relay-only notes on Drizzle projects). Secrets with zero keys show calm guidance and **Add secret**. |
| **Loading** | Section switches render `Skeleton` rows and tables matching final height (zero CLS); Relay provisioning/waking shows a calm `StateBanner` (`loading`) with automatic refresh. |
| **Error** | Unreachable database or failed Relay setup renders `StateBanner` (`error`) in plain human language with **Try again** — zero raw HTTP status numbers or backend slugs. SQL query errors show inline beside the query editor without clearing the typed SQL. |
| **Populated** | Sub-menu with counts (`tabular-nums`); **Tables** (editable Data grid + Schema & RLS), **SQL Editor** results grid, **Files** buckets, **Functions** list with build version, **Auth** methods + copy controls, and masked **Secrets** rows with explicit environment tags. |
| **Mobile** | Opened from the mobile Tools bottom sheet into a `Dialog` sheet with horizontal scrollable Database sub-menu, one-column views, `>=44px` controls, `>=16px` SQL/secret inputs, `data-nv-scroll` tables, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: inline inside the unified Workspace Stage of `AppShell.svelte` with left vertical sub-menu (`w-44`) beside section content (no floating scrim drawer).
- Tablet `820×1180`: collapsed overlay sidebar drawer with inline `~450px` Workspace Stage and `data-nv-scroll` grids capped inside viewport bounds.
- Mobile `390×844` and `320px` reflow: Tools bottom sheet → `Dialog` sheet with horizontal scrollable sub-menu, one-column layout, `data-nv-scroll` read-only table data, zero page overflow.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` tokens, primitives, and `StateBanner` inside `DatabaseStudio.svelte` and `SecretsPanel.svelte`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/projects/[id]/DatabaseStudio.svelte` and `src/routes/(app)/projects/[id]/panels/SecretsPanel.svelte`.

## Notes from the preview
- Monitor figures in `/redesign` do not vary by range; production calls `project_usage.rs` and `deploy/metrics`.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
