# APPS-04 — Check traffic, usage and problems of a live app

- **Status:** `proposed`
- **Domain:** APPS
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_usage.rs`, `project_issues.rs`, `usage.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/APPS-04-usage-and-issues.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As the owner of a live app, I want traffic, resource use and runtime problems in one place, so that I know it is healthy and what it costs.

## Acceptance
- Usage shows real numbers for the chosen range, with cost in Rp.
- Issues list errors with when they started and an "Ask Koda to fix" action.

## Happy path
1. Open an app in `/(app)/projects/[id]` and open **Monitor** (live traffic, uptime, latency, container CPU/memory, and grouped runtime client errors over `1h | 24h | 7d`), **Usage** (monthly token usage and Rupiah spend via `usd_to_idr`), or **Issues** (the project's Kanban issue board).
2. Switch the Monitor range (`1h`, `24h`, `7d`) to inspect real visitor/request trends and error rates in `ChartCard` (with built-in `Chart / Table` toggle), uptime share, top pages, referral sources, and recent container logs.
3. Switch months (`YYYY-MM`) in **Usage** to check total tokens, calls, own-key vs Nomi-credit share, and cost in `Rp` (`tabular-nums`), broken down by model and (for project admins) by teammate.
4. Review grouped runtime errors in Monitor (with **Ask Koda to fix**) or open **Issues** to file a bug/task, move an issue into **Ready to dev** so Koda picks it up automatically, or **Retry** a failed crew issue.

## States
| State | Behaviour |
|---|---|
| **Empty** | Before the app is published, Monitor shows `StateBanner` (`empty`) ("Publish your app to see live traffic, uptime, and runtime errors.") with an emerald **Publish** CTA; unmeasured fields on a newly live app display "Not measured yet" instead of synthetic zeroes. Usage with zero calls in the selected month shows "No crew usage recorded for this month yet." Issues with zero cards shows "No issues yet — file a bug or task to track fixes and hand them to Koda." |
| **Loading** | Switching Monitor ranges (`1h | 24h | 7d`), Usage months, or opening the Issues board renders `Skeleton` cards and table rows matching final heights (zero CLS) while `/projects/[id]/monitor`, `/projects/[id]/usage`, and `/projects/[id]/issues` fetch real data. |
| **Error** | If Monitor metrics, Usage, or the Issues board cannot be loaded, `StateBanner` (`error`) explains in plain language ("Couldn't load live metrics right now." / "Couldn't load usage for this month." / "Couldn't load the issues board right now.") with a **Try again** button — zero raw HTTP status numbers or backend error codes — while unaffected panels remain usable. Failed crew issues show a calm status badge with **Retry**. |
| **Populated** | Monitor shows `tabular-nums` KPI cards, `ChartCard` with accessible `Chart / Table` toggle, uptime/sources/top pages (`DataViewCard`), container CPU/memory stats, and real grouped `client_errors` (`message`, `path`, `count`, `last_seen`) with **Ask Koda to fix**; Usage shows monthly tokens, calls, and `Rp` cost (`tabular-nums`), model rows, and admin-only teammate rows; Issues displays the real Kanban board (`Backlog`, `Ready to dev`, custom columns, `Done`, `Closed`) with severity badges, creation timestamps, crew state (`queued | working | done | failed`), move controls, and **Ask Koda to fix** / **Retry**. |
| **Mobile** | Monitor, Usage, and Issues open from the mobile Tools sheet inside full-height `Dialog` bottom sheets; range and month controls use `Segmented` and `Select` (`>=44px` touch targets, `>=16px` inputs); KPI cards reflow to 2 columns (1 column at `320px`); `ChartCard` keeps its 1-tap `Table` view; Kanban columns and breakdowns scroll horizontally inside `data-nv-scroll` containers with zero page-level overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: Monitor, Usage, and Issues open inside the workspace ops stage beside the chat column; Kanban columns scroll smoothly inside a `data-nv-scroll` board container.
- Tablet `820×1180`: same structure with `320px` chat rail, responsive 2-column KPI grid, and `data-nv-scroll` tables/columns.
- Mobile `390×844` and `320px` reflow: full-height `Dialog` bottom sheets, `>=44px` controls, `>=16px` inputs, 1–2 column KPI cards, `data-nv-scroll` tables/board, zero horizontal overflow.

## Components
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/blocks/ChartCard.svelte`
- `src/lib/ui/blocks/DataViewCard.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Select.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Ported from `$lib/ds`: Monitor, Usage, and Issues sheets rebuilt cleanly on `$lib/ui/` (`OpsPanel`, `ChartCard`, `DataViewCard`, `StateBanner`, `Dialog`) with `tabular-nums` currency/counters and accessible `Chart / Table` toggles.
- New in `$lib/ui`: none.
- Route-local: Kanban issue board columns/move controls and monthly Rupiah usage breakdown inside `/(app)/projects/[id]`.

## Backend boundary
- Token usage and Rupiah spend map directly to `GET /api/projects/:id/usage?month=YYYY-MM` (`project_usage.rs`, returning `tokens`, `calls`, `own_key_tokens`, `spend_usd`, `usd_to_idr`, `by_model`, and `by_person` populated only when `shows_people` is true for project admins).
- Project issues map directly to the real Kanban board API (`GET /api/projects/:id/board`, `POST /api/projects/:id/issues/:number/move`, `POST /api/projects/:id/issues/:number/retry` in `project_issues.rs`) where moving an issue into `Ready to dev` queues it for Koda.
- Runtime traffic, uptime, container CPU/memory, logs, and grouped runtime errors map directly to `GET /api/projects/:id/deploy/metrics?range=1h|24h|7d` (including live beacon `client_errors: [{ message, path, count, last_seen }]`, `top_pages`, `sources`, `uptime`), `GET /api/projects/:id/deploy/usage`, and `GET /api/projects/:id/deploy/logs?tail=40`. The UI shows only real backend data and never fabricates synthetic crash stack traces.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
