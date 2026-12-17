# SET-06 — Manage a workspace, export my data or delete my account

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/workspaces`, `/(app)/settings/workspaces/[id]`, `/(app)/settings/legal`
- **Backend:** `orgs.rs`, `account.rs`, `legal.rs`, `project_export.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/SET-06-workspace-data-and-account.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As an owner, I want to manage members and billing of a workspace, export all my data (UU PDP) or delete my account clearly, so that I stay in control.

## Acceptance
- Members can be invited, changed and removed with clear roles.
- Export all data runs in the background and notifies when ready.
- Account deletion lists what is deleted, what is kept by law and when.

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
