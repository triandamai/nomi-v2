# BUILD-02 — Compare and pick a design with Sora

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/chat/[id]/design`
- **Backend:** `design_studio.rs`, `design_bridge.js`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/BUILD-02-design-with-sora.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want Sora to show a few design directions I can compare, revise and send to Koda, so that the app looks right before code is written.

## Acceptance
- Up to 3 full visual directions (`Design 1`, `Design 2`, `Design 3`) sit side by side on one zoomable canvas with names, palette swatches, and heading font pills.
- Selecting any radio card updates the primary CTA (`Build with Design X →`) and clicking it atomically approves, extracts `design-system.json`, and hands off straight to Koda.
- An optional zero-LLM `Swap palette` popover lets the user preview curated palettes on the active direction immediately (`POST /chat/[id]/api/design/swap-palette`), and I can also ask Sora to generate 3 more directions or leave pinned feedback.

## Happy path
1. Sora runs `generate_visual_directions` and opens the Design Studio with 3 side-by-side artboards (`Design 1`, `Design 2`, `Design 3`).
2. User zooms/inspects on canvas and clicks the radio card for their preferred direction (e.g. `Design 2`).
3. User clicks **`Build with Design 2 →`** (`POST /chat/[id]/api/design/select-and-build`), which approves the version, saves a deterministic `design-system.json` handoff (`0` LLM turns), dispatches Koda, and records a verified `direction_win` lesson in Sora's RAG memory.

## States
| State | Behaviour |
|---|---|
| **Empty** | Centered calm prompt explaining Sora's previews will appear here once she starts designing. |
| **Loading** | 3 side-by-side placeholder direction cards (`Design 1`, `Design 2`, `Design 3`) with `motion-safe:animate-pulse` while Sora crafts the first set (`aria-busy="true"`). |
| **Error** | Inline `role="alert"` banner inside the Direction Picker bar if `select-and-build` fails, or retryable canvas error card if `.pen` fails to load. |
| **Populated** | Zoomable OpenPencil canvas with radio Direction Picker strip, primary `Build with Design X →` CTA, `Generate 3 more`, and confirmed `Sent Design X to Koda` status banner after handoff. |
| **Mobile** | Direction radio cards scroll horizontally (`min-h-11` 44px touch targets) above full-width action buttons, with 320px reflow without clipped controls. |

## Viewports
- Desktop 1280×800: Single-row Direction Picker strip (left radio group, right `Generate 3 more` + `Build with Design X →`) above full-bleed zoomable canvas.
- Tablet 820×1180: Same single-row picker strip with horizontal scroll if 4 directions are present; zoom/fit toolbar anchored bottom-center.
- Mobile 390×844 and 320 reflow: Stacked 2-row picker (horizontal swipe radio cards on row 1, action buttons wrapping cleanly on row 2, all controls `>= 44px`).

## Components
- `DesignCanvas` (`$lib/ds/design/DesignCanvas.svelte`), `OpenPencilViewer` (`$lib/ds/design/OpenPencilViewer.svelte`), `Menu` (`$lib/ds/overlays/Menu.svelte`), `Icon` (`$lib/ds/foundations/Icon.svelte`).

## Design system decisions
- Ported from `$lib/ds`: `DesignCanvas` updated in place with semantic tokens only (zero raw hex in CSS, zero `transition: all`).
- New in `$lib/ui`: none yet (single-route Studio canvas; stays route/studio-scoped per Rule of Two).
- Route-local: `/(app)/chat/[id]/design/+page.svelte` wraps `DesignCanvas`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and covered by unit tests (`DesignCanvas.svelte.test.ts`)
- [ ] Production route on `$lib/ui` with a Playwright e2e
