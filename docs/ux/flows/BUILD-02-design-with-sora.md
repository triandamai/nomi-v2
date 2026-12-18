# BUILD-02 — Compare and pick a design with Sora

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/chat/[id]/design`
- **Backend:** `design_studio.rs`, `design_bridge.js`
- **Preview:** `/chat/[id]/design`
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
| **Empty** | Centered calm v4 card with bare Sora mascot explaining Sora's previews will appear here once she starts designing, plus a clear link back to chat. |
| **Loading** | 3 side-by-side `Card` + `Skeleton` direction placeholders (`Design 1`, `Design 2`, `Design 3`) with bare thinking Sora mascot while Sora crafts the first set (`aria-busy="true"`). |
| **Error** | Plain human `StateBanner` (`role="alert"`, zero raw HTTP/backend error codes) inside the Direction Picker bar if `select-and-build` or `swap-palette` fails, or retryable `StateBanner` card inside `OpenPencilViewer` if `.pen` fails to load. |
| **Populated** | Zoomable dot-grid OpenPencil canvas with radio Direction Picker strip, zero-LLM `Swap palette` popover, version switcher, Export PNG/PDF/Copy link popover with `Toast` feedback, primary emerald `Build with Design X →` CTA, `Generate 3 more`, pinned feedback, and confirmed `Sent Design X to Koda` banner after handoff. |
| **Mobile** | Direction radio cards scroll horizontally (`>=44px` touch targets) above a container-adaptive footer (`Swap palette` + `Generate 3 more` 50/50 over full-width emerald `Build with Design X →`), bottom-sheet popovers/dialogs, scrollable `>=44px` bottom toolbar, and zero horizontal overflow at `390px` and `320px`. |

## Viewports
- Desktop 1280×800: Sticky `TopBar` + single-row Direction Picker strip (left radio group, right `Swap palette` + `Generate 3 more` + `Build with Design X →`) above full-bleed dot-grid zoomable canvas with floating bottom toolbar and top-right Layers/Tokens/Checks inspector.
- Tablet 820×1180: Direction Picker adapts cleanly without clipped controls; zoom/tool dock anchored bottom-center.
- Mobile 390×844 and 320 reflow: Stacked 2-row picker (horizontal radio cards on row 1, adaptive 2+1 `>=44px` action grid on row 2), bottom-sheet popovers/dialogs for palette swap, version switch, export, pinned notes, and inspector, with `scrollWidth <= clientWidth`.

## Components
- `src/lib/ui/shells/TopBar.svelte`, `src/lib/ui/primitives/Button.svelte`, `src/lib/ui/primitives/Popover.svelte`, `src/lib/ui/primitives/Badge.svelte`, `src/lib/ui/primitives/Card.svelte`, `src/lib/ui/primitives/Dialog.svelte`, `src/lib/ui/primitives/Skeleton.svelte`, `src/lib/ui/primitives/Textarea.svelte`, `src/lib/ui/primitives/Checkbox.svelte`, `src/lib/ui/primitives/Toast.svelte`, `src/lib/ui/blocks/StateBanner.svelte`
- Studio modules: `src/lib/design/DesignStudio.svelte`, `src/lib/design/OpenPencilViewer.svelte`
- Shared foundations: `src/lib/ds/agents/Mascot.svelte`, `src/lib/ds/foundations/Icon.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` + `--nv-*` OKLCH tokens: `src/lib/design/DesignStudio.svelte` and `src/lib/design/OpenPencilViewer.svelte` replace the legacy `$lib/ds/design/` studio UI on `/(app)/chat/[id]/design` and are ready to embed inside `/(app)/projects/[id]` Design tab (`BUILD-01`), while legacy `$lib/ds/design/*` remains frozen for `test:twins`.
- New in `$lib/ui`: none (composed entirely from existing `$lib/ui/` shells, primitives, and blocks).
- Route-local: `/(app)/chat/[id]/design/+page.server.ts` sets `v4: true` and `+page.svelte` wraps `DesignStudio` in `[data-nv-root][data-theme={theme}]`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and covered by Chromium component tests (`src/lib/design/DesignStudio.svelte.test.ts`)
- [ ] Production route on `$lib/ui` with a Playwright e2e
