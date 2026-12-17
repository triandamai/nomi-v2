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
Not designed yet.

## States
| State | Behaviour |
|---|---|
| **Empty** | Not designed yet. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet. |
| **Populated** | Not designed yet. |
| **Mobile** | Not designed yet. |

## Viewports
- Desktop 1280×800: not designed yet.
- Tablet 820×1180: not designed yet.
- Mobile 390×844 and 320 reflow: not designed yet.

## Components
None yet.

## Design system decisions
- Ported from `$lib/ds`: none yet.
- New in `$lib/ui`: none yet.
- Route-local: none yet.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
