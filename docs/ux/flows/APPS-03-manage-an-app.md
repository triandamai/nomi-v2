# APPS-03 — Rename, move, transfer or delete an app

- **Status:** `shipped`
- **Domain:** APPS
- **Routes:** `/(app)/projects`
- **Backend:** `projects.rs`, `project_transfers.rs`, `project_members.rs`
- **Preview:** `/redesign?view=apps`
- **Flow:** `docs/ux/flows/APPS-03-manage-an-app.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As an app owner, I want to rename, move to another workspace, transfer or delete an app safely, so that housekeeping never breaks a live app.

## Acceptance
- Every card menu action runs inside v4 `$lib/ui/primitives/Dialog.svelte` inside `ChatWorkspaceShell.svelte`.
- Each action plainly states what happens to the live address, database, and collaborators before confirming.
- Delete and transfer require exact typed confirmation of the app name; transfer waits for the recipient to accept.

## Happy path
1. Open the app card menu (`Popover` on desktop/tablet, bottom `Dialog` sheet on mobile) inside `/(app)/projects`.
2. Choose **Rename**, **Move to workspace**, **Transfer**, or **Delete**.
3. Review the plain-language impact note (live address, data, collaborators); type the app name for Delete or Transfer.
4. Confirm; a `Toast` confirms the update and refreshes the Apps Hub list in place.

## States
| State | Behaviour |
|---|---|
| **Empty** | When a user belongs to only one workspace, **Move to workspace** shows `StateBanner` (`empty`) ("Create another workspace first to move this app.") with a calm Close button. When searching transfer recipients yields zero hits, show "No matching teammates found." |
| **Loading** | Submitting any housekeeping dialog sets `loading` (`aria-busy`) on the confirming button, prevents duplicate submits, and disables Cancel only while the mutation is in flight. |
| **Error** | Failed rename, move, transfer, or delete displays a plain human `StateBanner` (`error`) inside the dialog ("Couldn't delete this app right now — your live app is still up.") with zero raw HTTP status numbers or backend error codes, keeping typed confirmation intact for retry. |
| **Populated** | Anchored `Popover` action menu per `ProjectCard` opening dedicated `Dialog` forms: inline **Rename** input, **Move** workspace selector (`Select` / `RadioGroup`), **Transfer** recipient picker + pending acceptance badge, and danger-toned **Delete** requiring exact typed name match before enabling **Delete app**. |
| **Mobile** | Action menus and confirmations render as safe-area bottom `Dialog` sheets with `>=44px` rows, `>=16px` confirmation inputs, and `@container (max-width: 440px)` equal-width or priority-stacked footer buttons at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: anchored `Popover` menu on `ProjectCard` opening centered `Dialog` modals.
- Tablet `820×1180`: anchored `Popover` menu opening viewport-capped centered `Dialog` modals.
- Mobile `390×844` and `320px` reflow: bottom-sheet `Dialog` menus and forms with `>=44px` targets, `>=16px` inputs, zero horizontal overflow.

## Components
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Select.svelte`
- `src/lib/ui/primitives/RadioGroup.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Toast.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` inside `ChatWorkspaceShell.svelte`, replacing legacy `$lib/ds/projects` rename/move/stop/delete dialogs.
- New in `$lib/ui`: none.
- Route-local: typed-name confirmation guard and workspace/recipient lookup actions inside `/(app)/projects`.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
