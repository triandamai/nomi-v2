# BUILD-01 — Build an app with Koda and watch the preview

- **Status:** `designed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_build.rs`, `project_runtime.rs`, `project_sandbox.rs`, `project_versions.rs`
- **Preview:** `/redesign?view=build`
- **Flow:** `docs/ux/flows/BUILD-01-build-workspace.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want chat on one side and a live preview on the other while Koda builds, so that I see every change as it happens.

## Acceptance
- Chat and preview sit side by side on desktop with a draggable divider (270–620px).
- Each prompt produces a new version with a short summary and a toast.
- The preview runs the real app and can switch desktop or phone width.
- On phones, a Chat | Preview switch shows one pane at a time.

## Happy path
1. Open an app (Warung Kopi Menu).
2. Type a change and send; the thinking timeline shows the work.
3. A new version (`vN`) appears with "Updated to vN" in a `MilestoneCard` and confirmation toast.
4. Try it in the live preview (tap drinks, "Pay with QRIS") and switch between desktop and phone preview frames.
5. Publish when ready (BUILD-07).

## States
| State | Behaviour |
|---|---|
| **Empty** | Brand-new app before the first build shows a calm `StateBanner` (`empty`) in the preview stage with a bare live Koda mascot (`idle`), plain title ("Nothing built yet"), and guidance ("Describe what you want to build in chat and Koda will assemble your live preview.") with a single action focusing the composer. Inside an open demo app with an empty order, the preview reads "Tap any drink to start an order." |
| **Loading** | While Koda works on a prompt, `ThinkingTimeline` streams live steps inside the chat thread while the previous preview remains interactive. While the preview sandbox or dev server boots (`waking` or first build), the stage shows `StateBanner` (`loading`) with calm `Skeleton` layout placeholders and plain status ("Starting your preview…") without blocking the chat composer. |
| **Error** | Build failure, unreachable sandbox, or crashed preview renders `StateBanner` (`error`) on the stage (and `RunStateCard` `failed` in chat when a turn fails) in plain human language — zero raw HTTP status numbers, backend codes, or stack traces — offering **Ask Koda to fix** and **Restart preview** while preserving the user's draft prompt and keeping `BuildConsole` one tap away. |
| **Populated** | Live sandboxed app preview (e.g., Warung Kopi POS with Es Kopi Susu Gula Aren Rp 24.000, Matcha Oat Latte Rp 32.000) beside Koda's chat thread, `MilestoneCard` version snapshots (`tabular-nums`), desktop/phone toggle in `PreviewBar`, and `BuildConsole` collapsed by default into a quiet 1-line dock. |
| **Mobile** | Compact 2-row `PreviewBar` (`>=44px` touch targets, live 20px mascot, `< Back`, Tools sheet, emerald `Publish`, `Chat | Preview` switch, and Console button); one pane visible at a time inside `100dvh` with safe-area padding, `>=16px` composer input, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: resizable split (`270–620px` chat column with a keyboard-operable `role="separator"` divider) beside the live preview stage; `BuildConsole` collapsed by default.
- Tablet `820×1180`: chat column fixed at `320px` beside the preview stage; tool sheets open as centered `Dialog` modals or anchored `Popover` menus.
- Mobile `390×844` and `320px` reflow: one pane at a time (`Chat | Preview`), `>=44px` touch targets, adaptive `@container (max-width: 440px)` card footers (1-button full-width, 2-button 50/50), drink grid stacks to 1 column under `360px`, zero horizontal overflow.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/blocks/MilestoneCard.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/BuildConsole.svelte`
- `src/lib/ui/blocks/ChatTurn.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` workspace parts rebuilt cleanly on `$lib/ui/` blocks and `--nv-*` OKLCH tokens.
- New in `$lib/ui`: none.
- Route-local: resizable split pane (`role="separator"`), sandbox heartbeat loop, and live iframe frame host.

## Backend boundary
- Preview lifecycle reads real `SandboxStatus.phase` (`idle | waking | running | stopping | stopped | error`) and `preview_ready` from `GET /api/projects/:id/sandbox`, keeps the sandbox awake via `GET /api/projects/:id/runtime?runtime=sandbox`, and restarts via `POST /api/projects/:id/sandbox/start|stop`.
- Static projects render through signed `/projects/[id]/preview/~<grant>/` without starting a container sandbox.

## Notes from the preview
- The `/redesign` preview always shows the Warung Kopi POS whichever app is open; production renders the real app preview.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
