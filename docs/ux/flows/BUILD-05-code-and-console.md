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
1. Open the Code tab from `PreviewBar` (or the mobile Tools sheet).
2. Pick a file in the file tree to read its server-highlighted, line-numbered code.
3. Click **Ask Koda about this file** to attach the file reference to the next prompt in chat.
4. Expand `BuildConsole` from its quiet bottom dock to read live runtime logs and error counts.

## States
| State | Behaviour |
|---|---|
| **Empty** | An app with no source files yet shows `StateBanner` (`empty`) ("No files yet — ask Koda to build your first screen and your files will appear here.") with a single primary action focusing chat. Opening `BuildConsole` before any logs stream shows a calm line ("No logs yet — runtime output appears here once your preview runs."). |
| **Loading** | Picking a file shows line-shaped `Skeleton` placeholders in the code pane while `/projects/[id]/file?path=...` loads and highlights syntax on the server; `BuildConsole` shows a subtle loading row while attaching to the sandbox log offset stream. |
| **Error** | If a file cannot be opened or saved, the code pane displays `StateBanner` (`error`) in plain human copy ("Couldn't open this file right now.") with **Try again** — zero raw HTTP status numbers or backend slugs. Binary files display a calm non-error notice ("This file can't be previewed as text."). When runtime logs report errors, `BuildConsole` shows a live error count pill (`tabular-nums`, never color-only) and an **Ask Koda to fix** button that sends the failing log excerpt straight into chat. |
| **Populated** | Collapsible folder/file tree beside line-numbered code inside a `data-nv-scroll` container (trapped horizontal/vertical scroll, `tabular-nums` line numbers, icon-swap Copy, edit/save where permitted, and **Ask Koda about this file**); `BuildConsole` stays collapsed by default and expands with live streaming logs, Copy, Clear, and error count. |
| **Mobile** | Code opens from the mobile Tools sheet and stacks cleanly into one column (a `>=44px` file picker trigger / collapsible list above the `data-nv-scroll` code pane — never a cramped fixed-width side-by-side tree); `BuildConsole` opens as a bottom drawer with `>=44px` controls, `>=16px` editor input when editing, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: file tree (`220px`) beside line-numbered code viewer in the workspace stage, next to the resizable chat column; `BuildConsole` docked collapsed below.
- Tablet `820×1180`: same layout with a `320px` chat column and `data-nv-scroll` horizontal scroll for long code lines.
- Mobile `390×844` and `320px` reflow: stacked single column (file selector above `data-nv-scroll` code pane), `>=44px` actions, adaptive `@container (max-width: 440px)` footers, zero page overflow.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/BuildConsole.svelte`
- `src/lib/ui/blocks/CodeDiffCard.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` code viewer rebuilt on `$lib/ui/` tokens and `data-nv-scroll` scrolling rules.
- New in `$lib/ui`: none.
- Route-local: workspace file tree, server-highlighted line renderer, and sandbox log poller.

## Backend boundary
- File reads, edits, and deletes use `GET|PUT|DELETE /projects/[id]/file` backed by `project_edit.rs` (server-side syntax tokenization via `highlightLines`).
- Live logs poll `GET /api/projects/:id/sandbox/logs?offset=` for sandboxed apps and `GET /api/projects/:id/deploy/logs?tail=40` for published runtime logs; errors are detected from real log lines without synthetic entries.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
