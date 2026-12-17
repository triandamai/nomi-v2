# BUILD-06 — Inspect data, secrets and health

- **Status:** `designed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_database.rs`, `project_database_edit.rs`, `project_secrets.rs`, `project_relay.rs`, `project_usage.rs`
- **Preview:** `/redesign?view=build&tool=database`
- **Flow:** `docs/ux/flows/BUILD-06-data-and-ops.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder with a stateful app, I want to see and edit database tables, manage secrets and check health, so that I can run the app without a terminal.

## Acceptance
- Development and production data are clearly separated.
- Database opens a studio sub-menu with five sections: Tables, SQL Editor, Files (storage buckets), Functions (edge functions), and Auth (methods, OIDC, secrets warning, API URL/anon key).
- Tables show row counts, open into a scrollable editable grid, and toggle to Schema & RLS columns/policies when Relay-backed.
- SQL Editor runs SQL against the selected environment (`⌘Enter` / `Ctrl+Enter`) and renders execution time, affected rows, or error details.
- Secrets are masked; adding one says which environment it goes to.

## Happy path
1. Open Database; switch Development or Production.
2. Use the Database sub-menu to inspect Tables (Data or Schema & RLS), run a query in SQL Editor, check Files buckets, inspect deployed Functions, and view Auth & API connection details.
3. Open Secrets (or follow the missing-secrets shortcut from Auth) to add a key.
4. Open Monitor for traffic over 1h, 24h or 7d.

## States
| State | Behaviour |
|---|---|
| **Empty** | "This project does not use a database yet…", plus per-section empty states for storage buckets, edge functions, and sign-in methods (or Relay-only notes on Drizzle projects). |
| **Loading** | Loading status inside the active Database section and Relay provisioning/waking notice with automatic refresh. |
| **Error** | Database unreachable empty state, Relay setup failed notice with retry button, and inline SQL query error notice. |
| **Populated** | Sub-menu with counts; Tables (Data grid + Schema & RLS), SQL Editor results grid, Files buckets, Functions list with build version, and Auth methods + API connection copy controls. |
| **Mobile** | Bottom sheet with horizontal scrollable Database sub-menu, one-column views, and read-only table data. |

## Viewports
- Desktop 1280×800: tool sheet in the stage with left vertical sub-menu (`w-44`) beside section content.
- Tablet 820×1180: same, capped at viewport width (`max-w-full`).
- Mobile 390×844 and 320 reflow: bottom sheet with horizontal scrollable sub-menu and one-column layout.

## Components
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/routes/(app)/projects/[id]/DatabaseStudio.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` database and monitor parts (`WorkspaceSheet`, `TableChip`, `RowsGrid`, `Segmented`, `Notice`, `Tag`, `SectionLabel`, `EmptyState`).
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/projects/[id]/DatabaseStudio.svelte` (used by desktop `WorkspacePage.svelte` and mobile `PhoneWorkspace.svelte`).

## Notes from the preview
- Monitor figures do not change with the range in the preview.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
