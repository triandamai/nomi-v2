# APPS-02 — Create a new app or import a repo

- **Status:** `shipped`
- **Domain:** APPS
- **Routes:** `/(app)/projects`
- **Backend:** `projects.rs`, `project_import.rs`, `github.rs`
- **Preview:** `/redesign?view=apps`
- **Flow:** `docs/ux/flows/APPS-02-create-or-import.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a builder, I want to start a web app, deck or video from a prompt or template, or import an existing GitHub repo, so that I can begin from where I am.

## Acceptance
- **Create new app** opens a v4 `Dialog` offering Web app, Presentation, and Video with concise descriptions.
- Starting a project sends the user straight into the Build Workspace (`BUILD-01`, `BUILD-03`, or `BUILD-04`) with the first prompt ready.
- Import asks for the repo, shows what Koda found and what it will change before importing.

## Happy path
1. Press **Create new app** from the Apps Hub toolbar or empty state (`APPS-01`).
2. Choose **Web app**, **Presentation**, or **Video** in `RadioGroup`, enter a name or starter prompt (or switch to GitHub repo import).
3. Submit; the button enters `loading` (`aria-busy`) while the project initializes and lands in the workspace.

## States
| State | Behaviour |
|---|---|
| **Empty** | Three project types (`Web app`, `Presentation`, `Video`) with plain one-line descriptions and an optional starter prompt field (`>=16px` mobile). Import tab shows an empty repo URL field with guidance on supported repos. |
| **Loading** | Submitting shows `loading` (`aria-busy`) on the primary button and keeps the dialog open with inputs disabled so double-submits cannot create duplicate projects. Import inspection shows a calm `Skeleton` summary before confirming. |
| **Error** | Plan limits, invalid repo URLs, or creation failures render a plain human `StateBanner` (`error`) inside the dialog ("You've reached your workspace app limit." / "Couldn't create this app right now — nothing was charged.") with zero raw HTTP status numbers or backend error codes, keeping entered text intact. |
| **Populated** | Three selectable app types with crisp active highlight, optional GitHub repo preview summary before confirming import, and immediate navigation into the new project workspace. |
| **Mobile** | `Dialog` transforms into a safe-area bottom sheet at `390×844` and `320px`, with `>=44px` radio rows, `>=16px` inputs, and `@container (max-width: 440px)` equal-width or stacked footer buttons. |

## Viewports
- Desktop `1280×800`: centered `Dialog` over `ChatWorkspaceShell.svelte` Apps Hub.
- Tablet `820×1180`: centered `Dialog` capped cleanly inside viewport margins.
- Mobile `390×844` and `320px` reflow: bottom-sheet `Dialog` with `>=44px` touch targets, `>=16px` inputs, adaptive footer, zero horizontal overflow.

## Components
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/RadioGroup.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` inside `ChatWorkspaceShell.svelte`, matching `/redesign` (`AppsListView.svelte`) and replacing legacy `$lib/ds/projects` new-app dialogs.
- New in `$lib/ui`: none.
- Route-local: project creation form action and GitHub import inspection step inside `/(app)/projects`.

## Notes from the preview
- GitHub import inspection is omitted from the static `/redesign` preview; production calls `project_import.rs`.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
