# BUILD-03 — Review and export a deck

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `design_studio.rs`, `project_export.rs`
- **Preview:** `/projects/p-deck`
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
1. Open a `presentation` project on `/(app)/projects/[id]`; **Sora** owns the Deck Studio end-to-end (no Rena/Koda hop required).
2. Browse numbered slide thumbnails along the rail and use arrow keys or click to inspect the active 16:9 slide stage alongside Sora's chat column.
3. Ask Sora to revise a specific slide (e.g. "Update Slide 3 pricing table to Rp 24.000"); Sora updates that slide version cleanly.
4. Click **Export** (`GET /api/sessions/:id/design/versions/:v/export`) to download the finished PDF or PPTX deck.

## States
| State | Behaviour |
|---|---|
| **Empty** | Fresh presentation project shows Sora's calm empty stage prompting the topic, audience, and slide count before Slide 1 renders. |
| **Loading** | Thinking timeline in Sora's chat plus shimmer placeholders on slides currently generating. |
| **Error** | Plain-language `StateBanner` if slide preview rendering or PDF/PPTX export fails, with one-click Retry and preserved prompt input. |
| **Populated** | Split workspace: Sora chat on the left, 16:9 slide canvas center with thumbnail filmstrip, slide counter (`Slide 2 of 8`), present/fullscreen toggle, and Export menu. |
| **Mobile** | `Chat | Slides` top switcher on 390px; horizontal swipeable slide filmstrip below the 16:9 stage and bottom-sheet export options. |

## Viewports
- Desktop 1280×800: resizable Sora chat pane + 16:9 slide stage + vertical/filmstrip slide thumbnails.
- Tablet 820×1180: 320px chat column beside scaled 16:9 slide stage.
- Mobile 390×844 and 320 reflow: single active pane (`Chat` or `Slides`) with 44px controls and horizontal thumbnail strip.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: studio header and export sheet aligned with `$lib/ui` tokens.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/projects/[id]/PresentationStudio.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
