# APPS-04 — Check traffic, usage and problems of a live app

- **Status:** `proposed`
- **Domain:** APPS
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_usage.rs`, `project_issues.rs`, `usage.rs`
- **Preview:** `/projects/p1`
- **Flow:** `docs/ux/flows/APPS-04-usage-and-issues.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As the owner of a live app, I want traffic, resource use and runtime problems in one place, so that I know it is healthy and what it costs.

## Acceptance
- Usage shows real numbers for the chosen range, with cost in Rp.
- Issues list errors with when they started and an "Ask Koda to fix" action.

## Happy path
1. Open `/(app)/projects/[id]` and switch to the **Monitor / Health** tool panel (`GET /api/projects/:id/deploy/{metrics,usage,logs}` and `/api/projects/:id/board`).
2. Toggle the range (`1h`, `24h`, `7d`, `30d`) to inspect requests, latency, database/storage usage, and estimated cost in Rp.
3. Review captured runtime issues or Ask **Iris** (read-only live log & DB inspector after `request_access` approval), then click **Ask Koda to fix** to attach the error trace directly into a **Koda** repair turn.

## States
| State | Behaviour |
|---|---|
| **Empty** | Unpublished or freshly deployed app with zero traffic displays calm zeroed KPI cards and "No runtime issues recorded" badge. |
| **Loading** | Skeleton KPI tiles and chart shimmer while time-range metrics load. |
| **Error** | Plain-language `StateBanner` with Retry if telemetry fetch fails, without hiding access to Deployments or Rollback. |
| **Populated** | Time-range selector, request & latency `ChartCard`, Rp usage breakdown, and runtime issue rows with first-seen timestamp and one-click **Ask Koda to fix**. |
| **Mobile** | Monitor opens inside the 390px tools bottom sheet with stacked KPI cards, responsive sparkline chart, and full-width 44px **Ask Koda to fix** buttons. |

## Viewports
- Desktop 1280×800: Monitor/Ops panel beside chat with 3-column KPI strip, traffic chart, and issue list.
- Tablet 820×1180: 2-column KPI grid above chart and issues list.
- Mobile 390×844 and 320 reflow: single-column bottom-sheet view with scrollable log/issue cards.

## Components
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/blocks/ChartCard.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: telemetry tiles unified on `OpsPanel` and `ChartCard`.
- New in `$lib/ui`: none.
- Route-local: monitor section inside `src/routes/(app)/projects/[id]/WorkspacePage.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
