# BUILD-03 — Review and export a deck

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `design_studio.rs`, `project_export.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/BUILD-03-deck-studio.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want Sora to create a slide deck I can review slide by slide and export as PDF or PPTX, so that I can present it anywhere.

## Acceptance
- Slides show as thumbnails plus a large view; arrow keys move between slides.
- Asking for a change on one slide only changes that slide.
- Export shows progress and gives a download when done.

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
