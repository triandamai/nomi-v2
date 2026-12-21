# BUILD-05 — Read the code and the live logs

- **Status:** `designed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_sandbox.rs`, `project_edit.rs`, `project_runtime.rs`
- **Preview:** `/redesign?view=build&tool=code`
- **Flow:** `docs/ux/flows/BUILD-05-code-and-console.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a technical builder, I want to browse files, see the running app's logs and ask Koda about a file, so that I understand and steer the build.

## Acceptance
- File tree and line-numbered code view; quoting a file into chat attaches it to the next prompt.
- The console shows real logs with a live error count.

## Happy path
1. Open the Code tab.
2. Pick a file in the tree.
3. "Ask Koda about this file" quotes it into the composer.
4. Open the console to see runtime logs.

## States
| State | Behaviour |
|---|---|
| **Empty** | Fresh project before Koda scaffolds files displays an empty file tree state inviting the first build prompt. |
| **Loading** | Skeleton shimmer in the file tree and code pane while reading file contents from `ProjectStore`. |
| **Error** | Plain-language inline error banner with Retry if a file fails to load, and live error count badge on `BuildConsole` when runtime exceptions appear. |
| **Populated** | File tree and code view for the Warung Kopi app. |
| **Mobile** | Code is one of the tools in the mobile tools sheet; one column. |

## Viewports
- Desktop 1280×800: tree plus code beside the chat.
- Tablet 820×1180: same with a 320px chat column.
- Mobile 390×844 and 320 reflow: tree then code, stacked.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/BuildConsole.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` code viewer.
- New in `$lib/ui`: none.
- Route-local: file tree.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
