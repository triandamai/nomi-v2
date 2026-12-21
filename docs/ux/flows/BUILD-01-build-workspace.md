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
3. A new version (vN) appears with "Updated to vN".
4. Try it in the preview (tap drinks, "Pay with QRIS").
5. Publish when ready (BUILD-07).

## States
| State | Behaviour |
|---|---|
| **Empty** | Brand-new app before the first build shows Koda's calm starter stage while sandbox/WebContainer prepares; inside the Warung Kopi POS preview, an empty cart reads "Tap any drink to start an order." |
| **Loading** | Thinking timeline streams real tool actions while Koda writes code and the preview stage shows a calm booting state. |
| **Error** | Plain-language `StateBanner` when a build fails, sandbox is unreachable, or preview crashes, offering one-click **Ask Koda to fix** and Retry without raw HTTP codes. |
| **Populated** | Warung Kopi POS with Es Kopi Susu Gula Aren Rp 24.000, Matcha Oat Latte Rp 32.000. |
| **Mobile** | Mobile bar with Back, tools sheet and Publish; Chat | Preview switch; console button. |

## Viewports
- Desktop 1280×800: resizable chat column plus preview stage.
- Tablet 820×1180: chat column fixed at 320px.
- Mobile 390×844 and 320 reflow: one pane at a time, drink grid 1 column under 360px.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/blocks/MilestoneCard.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/BuildConsole.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/build` workspace parts.
- New in `$lib/ui`: none.
- Route-local: resizable split.

## Notes from the preview
- The preview always shows the Warung Kopi POS whichever app is open; production renders the real app.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
