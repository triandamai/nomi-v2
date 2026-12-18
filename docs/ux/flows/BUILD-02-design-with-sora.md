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
- Up to 3 full visual directions (`Design 1`, `Design 2`, `Design 3`) sit side by side on a calm zoomable dot-grid canvas, each with an inline radio header directly above its artboard (`(•) Design 1`, `( ) Design 2`, `( ) Design 3`) and a crisp emerald selection ring on the active direction.
- On standalone `/(app)/chat/[id]/design`, a right Guided Sora rail walks through 3 steps (`Step 1 of 3: Pick a direction` → `Step 2 of 3: Choose your colors` → `Step 3 of 3: Ready to build`) with quick choices, inline zero-LLM color palette presets (`POST /chat/[id]/api/design/swap-palette`), `Generate 3 more`, prominent emerald `Build with Design X →` (`POST /chat/[id]/api/design/select-and-build`), and a Sora note composer (`POST /chat/[id]/api/design/refine`).
- In embedded mode (`embedded = true`, for `/(app)/projects/[id]` Design tab), the canvas pairs with a compact bottom action bar (`Swap palette` popover + `Generate 3 more` + `Build with Design X →`) without duplicating the workspace chat rail.

## Happy path
1. Sora runs `generate_visual_directions` and opens the Design Studio with 3 side-by-side artboards (`Design 1`, `Design 2`, `Design 3`) on the left canvas and the Guided Sora rail on the right.
2. User compares directions on canvas, selects a direction via its inline radio header (or keyboard `ArrowLeft`/`ArrowRight`), optionally tries instant color palettes in Step 2, or sends a note to Sora.
3. User clicks **`Build with Design 2 →`** (`POST /chat/[id]/api/design/select-and-build`), which approves the version, saves a deterministic `design-system.json` handoff (`0` LLM turns), dispatches Koda, and records a verified `direction_win` lesson in Sora's RAG memory.

## States
| State | Behaviour |
|---|---|
| **Empty** | Centered calm v4 card with bare Sora mascot explaining Sora's previews will appear here once she starts designing, plus a clear link back to chat. |
| **Loading** | 3 side-by-side `Card` + `Skeleton` direction placeholders (`Design 1`, `Design 2`, `Design 3`) with bare thinking Sora mascot while Sora crafts the first set (`aria-busy="true"`), scrollable from top without header clipping on mobile. |
| **Error** | Plain human `StateBanner` (`role="alert"`, zero raw HTTP/backend error codes) inside the Sora rail / embedded action bar if `select-and-build`, `swap-palette`, or `refine` fails, or retryable `StateBanner` card inside `OpenPencilViewer` if `.pen` fails to load. |
| **Populated** | 2-pane split on desktop (`> 860px`): zoomable dot-grid OpenPencil canvas with inline artboard radios + ultra-quiet floating zoom pill (`[ − % + ] [ Fit ]`, Comment, optional Theme toggle, optional Inspector) on the left, and the `344px` Guided Sora rail on the right with version switcher, Export PNG/PDF/Copy link popover with `Toast` feedback, 3-step segmented progress, inline palette chips, emerald `Build with Design X →`, and Sora note composer. |
| **Mobile** | Clean `TopBar` + `Canvas | Sora` `Segmented` switcher (`>=44px` targets): `Canvas` shows horizontal radio strip + touch pinch/pan artboard + ultra-quiet non-clipping zoom pill; `Sora` shows the full guided rail with `>=44px` action pills, 2-column palette chips, full-width emerald CTA, and `>=16px` composer input with zero horizontal overflow at `390px` and `320px`. |

## Viewports
- Desktop 1280×800: 2-pane split with 3 side-by-side artboards + inline radio headers + floating bottom zoom pill on the left (`~72%`) and the `344px` Guided Sora rail on the right.
- Tablet 820×1180: Switches to `TopBar` + `Canvas | Sora` segmented toggle so neither the canvas nor the Sora rail feels squeezed.
- Mobile 390×844 and 320 reflow: `TopBar` (Approved indicator moves neatly to subtitle so the project title stays readable at `320px`) + `Canvas | Sora` `44px` switcher, bottom-sheet dialogs for Inspector and pinned notes, edge-clamped Sora live cursor, and `scrollWidth <= clientWidth`.

## Components
- `src/lib/ui/shells/TopBar.svelte`, `src/lib/ui/primitives/Button.svelte`, `src/lib/ui/primitives/Popover.svelte`, `src/lib/ui/primitives/Badge.svelte`, `src/lib/ui/primitives/Card.svelte`, `src/lib/ui/primitives/Dialog.svelte`, `src/lib/ui/primitives/Segmented.svelte`, `src/lib/ui/primitives/Skeleton.svelte`, `src/lib/ui/primitives/Textarea.svelte`, `src/lib/ui/primitives/Checkbox.svelte`, `src/lib/ui/primitives/Toast.svelte`, `src/lib/ui/blocks/StateBanner.svelte`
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
