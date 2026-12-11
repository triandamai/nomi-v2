# BUILD-06 — Inspect data, secrets and health

- **Status:** `designed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_database.rs`, `project_database_edit.rs`, `project_secrets.rs`, `project_relay.rs`, `project_usage.rs`
- **Preview:** `/redesign?view=build&tool=database`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder with a stateful app, I want to see and edit database tables, manage secrets and check health, so that I can run the app without a terminal.

## Acceptance
- Development and production data are clearly separated.
- Tables show row counts and open into a scrollable grid.
- Secrets are masked; adding one says which environment it goes to.

## Happy path
1. Open Database; switch Development or Production.
2. Open a table (menu_items, orders, qris_payments).
3. Open Secrets to add a key.
4. Open Monitor for traffic over 1h, 24h or 7d.

## States
| State | Behaviour |
|---|---|
| **Empty** | "This project does not use a database yet…". Not designed yet: no secrets, no issues. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet: database unreachable. |
| **Populated** | menu_items (12), orders (48), qris_payments (39). |
| **Mobile** | Tools sheet, one column, keyboard-scrollable tables. |

## Viewports
- Desktop 1280×800: tool panel in the stage.
- Tablet 820×1180: same.
- Mobile 390×844 and 320 reflow: one column.

## Components
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/primitives/Segmented.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` database and monitor parts.
- New in `$lib/ui`: none.
- Route-local: none.

## Notes from the preview
- Monitor figures do not change with the range in the preview.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
