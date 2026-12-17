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
Not designed yet.

## States
| State | Behaviour |
|---|---|
| **Empty** | Not designed yet. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet. |
| **Populated** | Not designed yet. |
| **Mobile** | Not designed yet. |

## Viewports
- Desktop 1280×800: not designed yet.
- Tablet 820×1180: not designed yet.
- Mobile 390×844 and 320 reflow: not designed yet.

## Components
None yet.

## Design system decisions
- Ported from `$lib/ds`: none yet.
- New in `$lib/ui`: none yet.
- Route-local: none yet.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
