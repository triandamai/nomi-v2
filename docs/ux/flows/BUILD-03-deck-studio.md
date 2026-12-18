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
1. Open a presentation project in `/(app)/projects/[id]`; `TopBar` shows the deck title, slide count and version (`tabular-nums`), **Present**, **Export**, and emerald **Approve vN**, with a slide thumbnail strip on the left, uncluttered 16:9 stage + speaker notes in the center, and Sora's chat pane on the right.
2. Click thumbnails or press `ArrowLeft` / `ArrowRight` (or prev/next controls) to inspect each slide alongside its speaker notes.
3. Ask Sora in chat to change a specific slide; Sora produces a new version (`vN`) and refreshes the active slide cleanly.
4. Click **Export** to download **PDF** or **PPTX (notes kept)** with real progress feedback and file size, or click **Approve vN** when the deck is ready.

## States
| State | Behaviour |
|---|---|
| **Empty** | Before Sora produces the first deck version, the stage displays `StateBanner` (`empty`) with a bare live Sora mascot (`idle`), plain title ("No slides yet"), and guidance ("Tell Sora what this deck is for and she will draft the first version.") while Sora's composer stays ready. |
| **Loading** | While Sora drafts or revises slides, the stage shows calm 16:9 `Skeleton` slide frames alongside `ThinkingTimeline` in Sora's chat pane. While an export (`PDF` or `PPTX`) renders on the server, a `ProgressBlock` / persistent `Toast` reports real progress ("Preparing PDF for vN…") without blocking slide review. |
| **Error** | If exporting PDF/PPTX or approving a version fails, a `Toast` or `StateBanner` (`error`) states the plain human cause ("Couldn't prepare your PDF right now — nothing was charged.") with **Try again** — zero raw HTTP status numbers or backend slugs. If a slide iframe fails to load, the stage offers **Reload slide** while preserving chat history. |
| **Populated** | Scrollable left thumbnail rail (`aria-current="true"` on the active slide, inset `1px solid var(--nv-img-outline)`), 16:9 sandboxed slide preview with keyboard arrow navigation and speaker notes card below, **Present** full-screen link, **Export** menu (`PDF`, `PPTX`), and emerald **Approve vN** (settling into a quiet `Approved vN` badge once saved). |
| **Mobile** | Full-bleed mobile studio with `TopBar` (`< Back` to Apps, title, `tabular-nums` slide count & version), uncluttered 16:9 slide stage (`16px` horizontal inset preserving mobile viewport geometry), `>=44px` prev/next controls, horizontal thumbnail strip, speaker notes card, adaptive 50/50 footer (`Export` + `Approve`, `>=44px`), and an `Ask Sora` bar opening Sora's chat (`>=16px` input, zero horizontal overflow at `390×844` and `320px`). |

## Viewports
- Desktop `1280×800`: `TopBar` above 3-column layout (`160px` slide thumbnail rail, flexible 16:9 stage + notes up to `1040px`, `360px` Sora chat pane).
- Tablet `820×1180`: `TopBar` with slide thumbnail rail beside the 16:9 stage; Sora's chat opens via a collapsible sheet/drawer so the slide stage stays legible.
- Mobile `390×844` and `320px` reflow: single-column scrolling deck view with full-width 16:9 slide frame (`16px` inset), `>=44px` controls, `Dialog` bottom sheet for Export options, and dedicated `Ask Sora` chat screen with zero horizontal overflow.

## Components
- `src/lib/ui/shells/TopBar.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Toast.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/ProgressBlock.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/studio` header, thumbnails, slide nav, and speaker notes rebuilt cleanly on `$lib/ui/` tokens and primitives.
- New in `$lib/ui`: none.
- Route-local: sandboxed 16:9 deck iframe bridge (`preview-goto`), thumbnail rail, and speaker notes card inside `/(app)/projects/[id]`.

## Backend boundary
- Slide preview renders via `/design-preview/[token]/index.html#/<n>`; approvals post to `POST /api/sessions/:id/design/approval`; exports stream from `GET /api/sessions/:id/design/versions/:version/export?format=pdf|pptx` with real filename and downloaded blob size.
- **Omitted until backend lands:** a "Files" history list of previously rendered PDF/PPTX exports is intentionally omitted (never faked) because `GET /api/sessions/:id/design/exports` is not built yet (recorded in `frontend-new/BACKEND_TODO.md` under *A design's exports, listed*).

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
