# BUILD-04 — Review and export a video

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `design_studio.rs`, `project_export.rs`
- **Preview:** `/projects/p-video`
- **Flow:** `docs/ux/flows/BUILD-04-video-studio.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want Sora to make a short video I can play scene by scene and export as MP4, so that I can post it.

## Acceptance
- Scenes are listed with duration; playback can start from any scene.
- Export shows real progress and the final file size.

## Happy path
1. Open a `video` project on `/(app)/projects/[id]`; **Sora** crafts and updates the motion scenes end-to-end.
2. Inspect the scene timeline showing each scene's title and duration (e.g. `0:00–0:04 · Intro`), scrub or play from any scene on the preview stage.
3. Ask Sora in chat to adjust pacing, copy, or palette on a scene; review the updated playback immediately.
4. Click **Export MP4** to render and download the final video with live progress and file size readout.

## States
| State | Behaviour |
|---|---|
| **Empty** | Calm studio stage inviting a short brief (format, aspect ratio, duration, brand mood) before Sora generates Scene 1. |
| **Loading** | Scene cards show rendering shimmer and Sora's live thinking timeline while motion frames compile; MP4 export shows deterministic percentage progress. |
| **Error** | Plain-language `StateBanner` if scene playback or MP4 rendering fails, offering Retry without losing chat history or earlier versions. |
| **Populated** | Sora chat rail + video player stage + clickable scene timeline chips with timestamps, total duration badge, and **Export MP4** CTA. |
| **Mobile** | `Chat | Video` pane toggle at 390px with touch-friendly play/pause scrubber, horizontal scene strip, and bottom-sheet export dialog. |

## Viewports
- Desktop 1280×800: split Sora chat rail and video preview stage with bottom scene timeline.
- Tablet 820×1180: 320px chat rail beside adaptive video stage.
- Mobile 390×844 and 320 reflow: single pane at a time (`Chat` or `Video`) with 44px transport and export buttons.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/MediaBlock.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: studio transport and export controls styled with `--nv-*` tokens.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/projects/[id]/VideoStudio.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
