# BUILD-04 — Review and export a video

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `design_studio.rs`, `project_export.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/BUILD-04-video-studio.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want Sora to make a short video I can play scene by scene and export as MP4, so that I can post it.

## Acceptance
- Scenes are listed with duration; playback can start from any scene.
- Export shows real progress and the final file size.

## Happy path
1. Open a video project in `/(app)/projects/[id]`; `TopBar` shows the title, scene count, total length, version (`tabular-nums`), **Export MP4**, and emerald **Approve vN**, with a scene list on the left, uncluttered video stage + transport controls + active scene notes in the center, and Sora's chat pane on the right.
2. Click any scene row (start timestamp and `tabular-nums` duration) to seek playback straight to that scene, or use Play/Pause, Restart, scrubber, and Fullscreen controls.
3. Ask Sora in chat to refine a scene's copy, timing, or motion; Sora generates a new version (`vN`) and updates the player cleanly.
4. Click **Export MP4** to render and download the MP4 with real progress feedback and final file size (`KB` / `MB`), or click **Approve vN** when ready.

## States
| State | Behaviour |
|---|---|
| **Empty** | Before Sora produces the first video version, the stage shows `StateBanner` (`empty`) with a bare live Sora mascot (`idle`), plain title ("No video yet"), and guidance ("Describe the story, scenes, or product you want to highlight and Sora will assemble the first cut.") while Sora's chat composer stays ready. |
| **Loading** | While Sora drafts a new version or the sandboxed video runtime boots, the stage shows an aspect-ratio-safe `Skeleton` player alongside the server-parsed scene outline (preventing layout shift) and `ThinkingTimeline` in chat. During MP4 rendering, `ProgressBlock` / persistent `Toast` displays live export progress ("Preparing MP4 for vN…") and shows the real file size once ready to download. |
| **Error** | If MP4 rendering or version approval fails, a plain-language `Toast` or `StateBanner` (`error`) explains what happened ("Couldn't prepare your MP4 right now — nothing was charged.") with **Try again** — zero raw HTTP status numbers or backend error codes. If the video runtime stops responding, the stage offers **Reload player** without clearing the scene list or chat. |
| **Populated** | Left scene rail (`220px`) listing numbered scenes with start time (`0:00`) and duration (`tabular-nums`), central sandboxed player preserving aspect ratio, transport bar (Play/Pause, Restart, timeline scrubber with scene boundaries, spec readout e.g. `1920×1080 · 30fps`, Fullscreen), active scene notes below, **Export MP4**, and emerald **Approve vN**. |
| **Mobile** | Full-bleed single-column scrolling view with `TopBar` (`< Back` to Apps, title, `tabular-nums` scene count & length), full-width video player (`16px` horizontal inset preserving aspect ratio and mobile E2E geometry), `>=44px` transport controls and scene rows, active scene notes card, adaptive 50/50 footer (`Export MP4` + `Approve`, `>=44px`), and an `Ask Sora` bar opening Sora's chat (`>=16px` input, zero overflow at `390×844` and `320px`). |

## Viewports
- Desktop `1280×800`: `TopBar` above 3-column layout (`220px` scene rail, flexible aspect-fitted player + controls + scene notes, `360px` Sora chat pane).
- Tablet `820×1180`: `TopBar` with scene rail beside the video stage; Sora's chat opens in a collapsible sheet/drawer so controls remain uncrowded.
- Mobile `390×844` and `320px` reflow: single-column scrolling studio (`16px` stage inset, `>=44px` controls, 50/50 footer, dedicated `Ask Sora` chat screen) with zero horizontal overflow.

## Components
- `src/lib/ui/shells/TopBar.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Toast.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/ProgressBlock.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/studio` header, scene rows, player controls, and scene notes rebuilt cleanly on `$lib/ui/` tokens and primitives.
- New in `$lib/ui`: none.
- Route-local: sandboxed video iframe runtime bridge (`nomi-video` `play|pause|seek|state`), timeline scrubber, and scene list inside `/(app)/projects/[id]`.

## Backend boundary
- Video playback runs from `/design-preview/[token]/` paired with server-parsed scene outlines; approvals post to `POST /api/sessions/:id/design/approval`; exports stream from `GET /api/sessions/:id/design/versions/:version/export?format=mp4` reporting actual filename and downloaded blob size.
- **Omitted until backend lands:** a "Files" history list of previously rendered MP4 exports is intentionally omitted (never faked) because `GET /api/sessions/:id/design/exports` is not built yet (recorded in `frontend-new/BACKEND_TODO.md` under *A design's exports, listed*).

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
