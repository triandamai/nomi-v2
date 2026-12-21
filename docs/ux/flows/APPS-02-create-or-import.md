# APPS-02 — Create a new app or import a repo

- **Status:** `designed`
- **Domain:** APPS
- **Routes:** `/(app)/projects`
- **Backend:** `projects.rs`, `project_import.rs`, `github.rs`
- **Preview:** `/redesign?view=apps`
- **Flow:** `docs/ux/flows/APPS-02-create-or-import.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to start a web app, deck or video from a prompt or template, or import an existing GitHub repo, so that I can begin from where I am.

## Acceptance
- "Create new app" offers Web app, Presentation, Video.
- Import asks for the repo, shows what Koda found and what it will change before importing.

## Happy path
1. Press "Create new app".
2. Pick Web app, Presentation or Video.
3. Land in Build with the first prompt ready.

## States
| State | Behaviour |
|---|---|
| **Empty** | Three choices with one-line descriptions. |
| **Loading** | Primary button enters busy state while creating the project or while **Koda** scans an imported GitHub repository structure. |
| **Error** | Plain-language `StateBanner` when monthly app limit is reached (with plan link `SET-05`) or GitHub repository access fails. |
| **Populated** | Three app types. |
| **Mobile** | Dialog becomes a bottom sheet. |

## Viewports
- Desktop 1280×800: dialog.
- Tablet 820×1180: dialog.
- Mobile 390×844 and 320 reflow: bottom sheet.

## Components
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/RadioGroup.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/projects` new-app dialog.
- New in `$lib/ui`: none.
- Route-local: none.

## Notes from the preview
- GitHub import is not in the preview yet.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
