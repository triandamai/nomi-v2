# BUILD-02 — Compare and pick a design with Sora

- **Status:** `shipped`
- **Domain:** BUILD
- **Routes:** `/(app)/chat/[id]/design`
- **Backend:** `design_studio.rs`, `design_bridge.js`
- **Preview:** `/redesign?view=build&tool=design`
- **Flow:** `docs/ux/flows/BUILD-02-design-with-sora.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a builder, I want Sora to show a few design directions I can compare, revise and send to Koda, so that the app looks right before code is written.

## Acceptance
- Up to 3 full visual directions (`Design 1`, `Design 2`, `Design 3`) sit side by side on a calm zoomable dot-grid canvas, each with an inline radio header directly above its artboard and a crisp emerald selection ring on the active direction.
- Standalone `/(app)/chat/[id]/design` pairs the canvas with a `364px` Guided Sora rail walking through 3 steps (`Step 1 of 3: Pick a direction` → `Step 2 of 3: Choose your colors` → `Step 3 of 3: Ready to build`), zero-LLM palette presets, `Generate 3 more`, emerald `Build with Design X →`, and Sora note composer.
- While Sora draws, each finished part appears on its own artboard with a short fade, and her cursor names what she is working on (`Writing “Rp 18.000”`, `Placing a photo`). Only finished designs can be built.
- A design on the canvas matches its exported PNG and PDF: same positions, sizes, line breaks, fonts and colors.
- Embedded mode (`embedded = true`, inside `/(app)/projects/[id]` Design stage) pairs the canvas with a compact bottom action bar (`Swap palette`, `Generate 3 more`, `Build with Design X →`) without duplicating the workspace Chat Pane.

## Happy path
1. Sora runs `generate_visual_directions` and the Design Studio opens on 3 named, empty artboards that fill in part by part (`DesignDrawing` events) (`Design 1`, `Design 2`, `Design 3`) on the left canvas and the Guided Sora rail on the right.
2. Compare directions on canvas, pick one via its inline radio header (or `ArrowLeft`/`ArrowRight`), optionally try instant color palettes in Step 2, or send a refinement note to Sora.
3. Click **Build with Design X →** (`POST /chat/[id]/api/design/select-and-build`), approving the version, saving `design-system.json` (`0` LLM turns), and handing off to Koda.

## States
| State | Behaviour |
|---|---|
| **Empty** | Centered calm v4 card with bare Sora mascot explaining Sora's previews will appear here once she starts designing, plus a clear link back to chat. |
| **Loading** | 3 side-by-side `Card` + `Skeleton` direction placeholders (`Design 1`, `Design 2`, `Design 3`) with bare thinking Sora mascot while Sora crafts the first set (`aria-busy="true"`), scrollable from top without header clipping on mobile. |
| **Drawing** | The rail counts finished designs (`1 of 3 designs ready`) and shows what Sora is drawing, with **Stop**. On a phone and in the embedded stage this sits above the canvas. On a phone her cursor follows the design that is open. Zoom, position and the picked design stay as they are. A finished design can be built while the others are still being drawn, which stops Sora. |
| **Stopped** | `Sora stopped before finishing` with the finished count and **Ask Sora to finish**, in the rail, or above the canvas on a phone and in the embedded stage. It shows 3 seconds after she stops, or 45 seconds after opening a chat where nothing is being drawn, and never after a design is picked. |
| **Error** | Plain human `StateBanner` (`role="alert"`, zero raw HTTP status numbers or backend error codes) inside the Sora rail or embedded action bar if `select-and-build`, `swap-palette`, or `refine` fails, or retryable `StateBanner` card inside `OpenPencilViewer` if `.pen` fails to load. |
| **Populated** | 2-pane split on desktop (`> 860px`): zoomable dot-grid OpenPencil canvas with inline artboard radios + floating zoom pill (`− % + Fit`, Comment, Theme, Inspector) on the left, and the `364px` Guided Sora rail on the right with version switcher, Export PNG/PDF/Copy link popover with `Toast` feedback, 3-step progress, palette chips, emerald **Build with Design X →**, and note composer. |
| **Mobile** | Clean `TopBar` + `Canvas | Sora` `Segmented` switcher (`>=44px` targets): `Canvas` shows horizontal radio strip + pinch/pan artboard + non-clipping zoom pill; `Sora` shows the guided rail with `>=44px` pills, 2-column palette chips, full-width emerald CTA, and `>=16px` composer input with zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: 2-pane split with 3 side-by-side artboards + inline radio headers + floating bottom zoom pill (`~72%`) beside the `364px` Guided Sora rail (or embedded inline in `AppShell.svelte` Workspace Stage).
- Tablet `820×1180`: switches to `TopBar` + `Canvas | Sora` segmented toggle (or inline `~450px` stage inside `/(app)/projects/[id]` with collapsed sidebar drawer) so neither canvas nor rail feels squeezed.
- Mobile `390×844` and `320px` reflow: `TopBar` (Approved indicator moves neatly to subtitle so title stays legible at `320px`) + `Canvas | Sora` `44px` switcher, bottom-sheet `Dialog` for Inspector/notes, edge-clamped `PeerCursor`, and `scrollWidth <= clientWidth`.

## Components
- `src/lib/ui/shells/TopBar.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Textarea.svelte`
- `src/lib/ui/primitives/Checkbox.svelte`
- `src/lib/ui/primitives/Toast.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/PresenceStrip.svelte`
- `src/lib/ui/blocks/PeerCursor.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` + `--nv-*` OKLCH tokens: `src/lib/design/DesignStudio.svelte` and `src/lib/design/OpenPencilViewer.svelte` replace the legacy `$lib/ds/design/` studio on `/(app)/chat/[id]/design` and embed inside `/(app)/projects/[id]` Design stage (`BUILD-01`). Only shared `Mascot.svelte` and `Icon.svelte` are imported from `$lib/ds/`.
- New in `$lib/ui`: none.
- Route-local: `/(app)/chat/[id]/design/+page.server.ts` sets `v4: true` and `+page.svelte` wraps `DesignStudio` in `[data-nv-root][data-theme={theme}]`.

## Verification
- [x] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and covered by Chromium component tests (`src/lib/design/DesignStudio.svelte.test.ts`)
- [x] A live run replayed on the real page at 1440, 1280, 820, 390 and 320 px, three in dark and two in light
- [x] Canvas compared with the exported image on 66 screens, and element positions pinned by `src/lib/design/fixtures/exportLayout.json`
- [x] Production route on `$lib/ui` with a Playwright e2e
