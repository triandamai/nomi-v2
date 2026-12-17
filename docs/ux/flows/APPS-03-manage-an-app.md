# APPS-03 — Rename, move, transfer or delete an app

- **Status:** `proposed`
- **Domain:** APPS
- **Routes:** `/(app)/projects`
- **Backend:** `projects.rs`, `project_transfers.rs`, `project_members.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/APPS-03-manage-an-app.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As an app owner, I want to rename, move to another workspace, transfer or delete an app safely, so that housekeeping never breaks a live app.

## Acceptance
- Each action says what happens to the live address, data and collaborators.
- Delete and transfer need typed confirmation; transfer waits for the recipient.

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
