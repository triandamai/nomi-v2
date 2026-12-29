# BUILD-05 — Read the code and the live logs

- **Status:** `shipped`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_sandbox.rs`, `project_edit.rs`, `project_runtime.rs`
- **Preview:** `/redesign?view=build&tool=code`
- **Flow:** `docs/ux/flows/BUILD-05-code-and-console.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a technical builder, I want to browse files, see the running app's logs and ask Koda about a file, so that I understand and steer the build.

## Acceptance
- File tree and server-highlighted, line-numbered code view open inline inside the Workspace Stage; quoting or dragging a file attaches it to the next prompt in chat.
- `BuildConsole` sits under both Preview and Code (not Design), stays open when switching between the two, stays collapsed by default and expands to show real streaming runtime logs with a live error count (`tabular-nums`).

## Happy path
1. Select **Code** from the `256px` sidebar (or the mobile Tools bottom sheet) inside `AppShell.svelte`.
2. Pick a file in the file tree to read its server-highlighted, line-numbered code inside `data-nv-scroll`.
3. Click **Ask Koda about this file** (or drag the file into the Chat Pane) to attach it to the next prompt.
4. Expand `BuildConsole` from its quiet bottom dock to read live logs and error counts.

## States
| State | Behaviour |
|---|---|
| **Empty** | An app with no source files yet shows `StateBanner` (`empty`) ("No files yet — ask Koda to build your first screen and your files will appear here.") with a single primary action focusing chat. Opening `BuildConsole` before any logs stream shows a calm line ("No logs yet — runtime output appears here once your preview runs."). |
| **Loading** | Picking a file shows line-shaped `Skeleton` placeholders in `CodeBrowser.svelte` while `/projects/[id]/file?path=...` loads and highlights syntax on the server; `BuildConsole` shows a quiet loading row while attaching to the log stream. |
| **Error** | If a file cannot be opened or saved, the code pane displays `StateBanner` (`error`) in plain human copy ("Couldn't open this file right now.") with **Try again** — zero raw HTTP status numbers or backend slugs. Binary files display a calm non-error notice ("This file can't be previewed as text."). Runtime errors show a live error count pill (`tabular-nums`, never color-only) and **Ask Koda to fix** inside `BuildConsole`. |
| **Populated** | Collapsible folder/file tree beside line-numbered code inside a `data-nv-scroll` container (`tabular-nums` line numbers, icon-swap Copy, edit/save where permitted, and **Ask Koda about this file**); `BuildConsole` stays collapsed by default and expands with live streaming logs, Copy, Clear, and error count. |
| **Mobile** | Code opens from the mobile Tools bottom sheet and stacks cleanly into one column (`>=44px` file picker trigger above the `data-nv-scroll` code pane); `BuildConsole` opens as a bottom drawer with `>=44px` controls, `>=16px` editor input when editing, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: file tree (`220px`) beside line-numbered code viewer inside the inline Workspace Stage of `AppShell.svelte`, next to the resizable Chat Pane; `BuildConsole` docked collapsed below.
- Tablet `820×1180`: collapsed overlay sidebar drawer with inline `~450px` Workspace Stage and `data-nv-scroll` horizontal scroll for long code lines.
- Mobile `390×844` and `320px` reflow: stacked single column (file selector above `data-nv-scroll` code pane), `>=44px` actions, adaptive `@container (max-width: 440px)` footers, zero page overflow.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/BuildConsole.svelte`
- `src/lib/ui/blocks/CodeDiffCard.svelte`
- `src/lib/ui/blocks/PeerCursor.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` tokens and `data-nv-scroll` scrolling rules inside `src/routes/(app)/projects/[id]/components/CodeBrowser.svelte` and `$lib/ui/blocks/BuildConsole.svelte`.
- New in `$lib/ui`: none.
- Route-local: `CodeBrowser.svelte` (file tree, server-highlighted line renderer, inline edit/save, drag-to-quote) and sandbox log poller.

## Backend boundary
- File reads, edits, and deletes use `GET|PUT|DELETE /projects/[id]/file` backed by `project_edit.rs` (server-side syntax tokenization via `highlightLines`).
- Live logs poll `GET /api/projects/:id/sandbox/logs?offset=` for sandboxed apps and `GET /api/projects/:id/deploy/logs?tail=40` for published runtime logs; errors are detected from real log lines without synthetic entries.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
