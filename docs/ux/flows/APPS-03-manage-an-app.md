# APPS-03 — Rename, move, transfer or delete an app

- **Status:** `proposed`
- **Domain:** APPS
- **Routes:** `/(app)/projects`
- **Backend:** `projects.rs`, `project_transfers.rs`, `project_members.rs`
- **Preview:** `/projects`
- **Flow:** `docs/ux/flows/APPS-03-manage-an-app.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As an app owner, I want to rename, move to another workspace, transfer or delete an app safely, so that housekeeping never breaks a live app.

## Acceptance
- Each action says what happens to the live address, data and collaborators.
- Delete and transfer need typed confirmation; transfer waits for the recipient.

## Happy path
1. On `/(app)/projects`, open the `⋯` card menu or detail drawer for an app (e.g. `Warung Kopi POS`); all actions are deterministic (no LLM turn runs).
2. Choose **Rename** to update the display title without breaking `warungkopi.apps.nomi.build`, or **Move to workspace** to move the app between workspaces you own/administer.
3. Choose **Transfer ownership** to send a pending transfer invite to another user (stays live until accepted), or **Delete app** and type the exact app name to permanently take down the live URL and purge project storage.

## States
| State | Behaviour |
|---|---|
| **Empty** | Move dialog informs the user when they only belong to one workspace and offers creating a team workspace first. |
| **Loading** | Dialog confirm button locks with busy spinner while updating ownership, moving org bindings, or taking down live deployments. |
| **Error** | Plain-language `StateBanner` inside the dialog if typed confirmation mismatches, recipient email is not found, or permission is insufficient. |
| **Populated** | Action menu and v4 `Dialog` modals clearly stating live URL, database, and billing impact before confirming Rename, Move, Transfer, or typed-name Delete. |
| **Mobile** | Card `⋯` button opens a thumb-friendly bottom-sheet menu; confirmation dialogs render as bottom sheets with 50/50 `Cancel` + primary/danger 44px buttons. |

## Viewports
- Desktop 1280×800: popover action menu on `ProjectCard` opening centered confirmation `Dialog`.
- Tablet 820×1180: same popover and centered `Dialog`.
- Mobile 390×844 and 320 reflow: bottom-sheet action menu and bottom-sheet typed confirmation dialog.

## Components
- `src/lib/ui/blocks/ProjectCard.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: legacy `MoveDialog` and project menu replaced by `$lib/ui` `Dialog` and `Popover`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/projects/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
