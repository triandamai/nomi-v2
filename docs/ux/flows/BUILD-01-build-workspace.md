# BUILD-01 — Build an app with Koda and watch the preview

- **Status:** `shipped`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_build.rs`, `project_runtime.rs`, `project_sandbox.rs`, `project_versions.rs`
- **Preview:** `/redesign?view=build`
- **Flow:** `docs/ux/flows/BUILD-01-build-workspace.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a builder, I want chat on one side and a live preview on the other while Koda builds, so that I see every change as it happens.

## Acceptance
- Unified v4 layout on `$lib/ui/shells/AppShell.svelte`: `54px` primary spine + `256px` workspace sidebar + resizable Chat Pane (`270–620px` via keyboard-operable `role="separator"`) + unified inline Workspace Stage (no legacy `40px` tool rail and no floating scrim drawers).
- Each prompt produces a new version (`vN`) with a short summary in `MilestoneCard` and a confirmation `Toast`.
- A failed turn or a refused model switch says so in a short `Toast` with the next step and a dismiss button. It leaves on its own after 10 seconds, and on a phone it sits just above the composer.
- `Deployments` lists every publish from the moment it starts, also while the app's own database and backend are still being set up. One that stops there stays in the list as failed, with the reason in plain words and the details in its log.
- The live preview runs the real app inside `PreviewStage` with desktop/phone frame switching and collapsed-by-default `BuildConsole`.
- The preview's address bar shows the page on screen and can be edited: type a path and press Enter to open it, Escape to leave it as it was. It follows the app as it moves, but never over what is being typed.
- Code in chat and in the Code view is coloured in the browser as it comes on screen; the words are readable before the colours arrive.
- Apps run in the project's sandbox only, never in the person's browser. Opening a project whose sandbox is asleep or not made yet wakes it at once and says **Creating environment** or **Continuing environment**; Koda runs every command there.
- On mobile (`390×844` / `320px`), a 2-row `PreviewBar` hosts a `Chat | Stage` toggle and opens all tools from a bottom sheet.
- On mobile, the preview fills the screen edge to edge with square corners. The composer and the Edit, Select, Draw and Comment tools stay hidden behind a floating pencil; tapping it brings them back, and Done puts them away.
- On mobile, reload, the page address and the desktop/phone buttons share one row, with no status word.
- On mobile, teammates show as initial bubbles beside the `Chat | Stage` toggle (two, then `+N`); tapping them opens the people sheet with Follow.

## Happy path
1. Open an app in `/(app)/projects/[id]` inside `AppShell.svelte`.
2. Switch workspace tools inline from the `256px` sidebar (`Preview`, `Design`, `Code`, `Database`, `Deployments`, `Issues`, `Monitor`, `Domain`, `Secrets`, `Team`, `Settings`).
3. Type a change in the resizable Chat Pane and send; `ThinkingTimeline` streams live progress.
4. A new version (`vN`) appears with "Updated to vN" in `MilestoneCard` and a `Toast`.
5. Test the live preview across desktop/phone widths, expand `BuildConsole` if needed, and publish when ready (`BUILD-07`).

## States
| State | Behaviour |
|---|---|
| **Empty** | Brand-new app before the first build shows `StateBanner` (`empty`) in the Workspace Stage with a bare live Koda mascot (`idle`), plain title ("Nothing built yet"), and guidance ("Describe what you want to build in chat and Koda will assemble your live preview.") with a single action focusing the composer. |
| **Loading** | While Koda works on a prompt, `ThinkingTimeline` streams live steps inside the Chat Pane while the previous preview remains interactive. While the sandbox boots (`waking` or first build), the stage shows `StateBanner` (`loading`) with calm `Skeleton` placeholders and plain status ("Creating environment" for a new sandbox, "Continuing environment" for one that was asleep, then "Starting the app") without blocking the composer. The page asks again every 5 seconds while it waits. After 2 minutes with nothing new it moves to **Error**, says it is taking longer than usual, offers **Start again**, and still shows the app if it comes up. |
| **Error** | Build failure, unreachable sandbox, crashed preview, or an environment that can't be started right now renders `StateBanner` (`error`) on the stage (and `RunStateCard` `failed` in chat when a turn fails) in plain human language — zero raw HTTP status numbers, backend codes, or stack traces — offering **Ask Koda to fix** and **Restart preview** while preserving the user's draft prompt and keeping `BuildConsole` one tap away. |
| **Populated** | `AppShell.svelte` (`54px` spine + `256px` sidebar) frames the resizable Chat Pane beside the unified inline Workspace Stage (`PreviewBar`, live sandboxed app preview with desktop/phone toggle, `MilestoneCard` snapshots with `tabular-nums`, and collapsed-by-default `BuildConsole` dock). |
| **Mobile** | Compact 2-row `PreviewBar` (`>=44px` touch targets, `< Back`, project status, Tools bottom-sheet trigger, emerald `Publish`, and `Chat | Stage` toggle); one pane visible at a time inside `100dvh` with safe-area padding, `>=16px` composer input, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: `AppShell.svelte` (`54px` spine + `256px` sidebar) + resizable Chat Pane (`270–620px`, `role="separator"`) + unified inline Workspace Stage (no legacy `40px` rail or floating scrim drawers).
- Tablet `820×1180`: `54px` spine with collapsed overlay sidebar drawer + Chat Pane + inline `~450px` Workspace Stage; tools open inline in the stage with zero clipping.
- Mobile `390×844` and `320px` reflow: 2-row `PreviewBar`, `Chat | Stage` switch showing one pane at a time, Tools bottom sheet (`Dialog`), adaptive `@container (max-width: 440px)` footers, `>=44px` targets, zero horizontal overflow.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/blocks/MilestoneCard.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/BuildConsole.svelte`
- `src/lib/ui/blocks/ChatTurn.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/blocks/PresenceStrip.svelte`
- `src/lib/ui/blocks/PeerCursor.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Unified responsive `WorkspacePage.svelte` rebuilt on `$lib/ui/shells/AppShell.svelte` (`54px` spine + `256px` sidebar + resizable Chat Pane + inline Workspace Stage) and `$lib/ui/` blocks — removing the separate legacy `PhoneWorkspace`, legacy `40px` tool rail, and floating scrim drawers.
- New in `$lib/ui`: none.
- Route-local: `SplitPane.svelte` (`role="separator"`), `PreviewStage.svelte`, `CodeBrowser.svelte`, `TurnQueueTray.svelte`, sandbox heartbeat loop, and live iframe frame host inside `/(app)/projects/[id]`.

## Backend boundary
- Preview lifecycle reads real `SandboxStatus.phase` (`idle | waking | running | stopping | stopped | error`) and `preview_ready` from `GET /api/projects/:id/sandbox`, keeps the sandbox awake via `GET /api/projects/:id/runtime?runtime=sandbox`, and restarts via `POST /api/projects/:id/sandbox/start|stop`.
- A private workspace's preview is framed from a host of its own (`ws-proxy/preview-host.js`), live reload included. If the workspace stopped, that host says it is waking up and opens the app when it is ready; expired links, lost access and an app that doesn't answer each get a plain sentence and the next step. An app that doesn't answer is looked at right away and started again, and the preview reloads once it is back.
- Static projects render through signed `/projects/[id]/preview/~<grant>/` without starting a container sandbox.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
