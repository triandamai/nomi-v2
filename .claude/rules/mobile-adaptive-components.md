# Mobile-Adaptive Components & Mobile UX (Critical)

Mobile adaptation is **mobile UX**, not merely shrinking a desktop card until it stops overflowing. Every component in `frontend-new/src/lib/ui/` MUST feel designed for a thumb on a `390px` phone (and reflow cleanly down to `320px`) using CSS container queries (`container-type: inline-size` + `@container (max-width: 440px)`).

## 1. Mobile Touch Targets (`44px` Minimum) & Mobile Type Hierarchy
- Desktop inline card buttons may use compact `size="sm"` (`30px` tall).
- Inside `@container (max-width: 440px)`, **every footer action button MUST upgrade to thumb-friendly mobile height (`min-height: 44px; font-size: var(--nv-text-control); border-radius: var(--nv-r-md);`)**. Never ship `30px` desktop buttons as primary actions on mobile cards.
- **Use the 5 semantic `--nv-text-*` tokens exclusively** (`--nv-text-kpi`, `--nv-text-title`, `--nv-text-body`, `--nv-text-control`, `--nv-text-meta`) so mobile hierarchy always stays unmistakably clear (`Title 16px > Body 14.5px > Control 14px > Meta 12.5px`, never sub-12px readable text and never ad-hoc half-pixel sizes).
- All interactive rows (list options, radio/checkbox rows, alternative links) must keep `min-height: 44px`, and inputs must use `font-size: 16px` to avoid iOS Safari auto-zoom.

## 2. Card Content vs. Footer Separation
- **Metadata, scope badges, and context tags belong in the card body** alongside the description — NEVER dumped into the action footer where they compete with CTA buttons (e.g. `Calendar` / `Gmail` scope chips live under the description, leaving the footer dedicated purely to the action).
- **Card header text must get full content width on mobile.** Never pinch a title or description between a mascot/avatar on the left and a status pill on the right:
  - Either put `[Status badge]` (left) + optional `[Review details]` utility action (right) on a top row inside the header above the title row and divider border (like `ApprovalCard`),
  - Or use a 2-row CSS Grid on `@container (max-width: 420px)` where Row 1 holds `[Mascot]` (left) + `[Status badge]` (right) and Row 2 lets title + detail span `grid-column: 1 / -1` (100% full width, like `ProgressBlock`).
- **Never leave a status pill orphaned** at the bottom of a header right above a border.

## 3. Consistent Card Footer Geometry (Desktop & Mobile)
- **Desktop (`> 440px`) — right-grouped actions:**
  - Group all card and dialog footer action buttons together on the trailing (right) edge (`justify-content: flex-end; gap: 8px;`), ordered secondary → primary (e.g. `[Cancel] [Send answers]`, `[Undo expense] [Open cashbook]`, `[Change plan] [Check first] [Start plan]`, `[Save details]`).
  - Never split two action buttons to opposite far-left and far-right corners of a footer. Reserve the leading (left) edge **only** for non-button informational readouts (e.g. a running total or short status note).
- **Mobile (`<= 440px`) — full-width thumb rows (DOM order = visual order):**
  - Never leave a desktop-sized button floating on the right (or left) with dead space beside it on mobile.
  - **1 action button** (e.g. `Save details`, `Review plan`, `Connect Google`, `Continue to checkout`): spans **100% full width**.
  - **2 action buttons** (e.g. `Decline` + `Approve`, `Undo expense` + `Open cashbook`, `Remind later` + `Done`, `Cancel` + `Send answers`): equal **50% / 50%** side-by-side (`grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); gap: 8px;`) with visible bordered secondary buttons. Never hardcode `grid-template-columns: 1fr 1fr` on a container that might render only 1 button.
  - **3+ action buttons** (e.g. `Change plan` + `Check first` + `Start plan`): 2 secondary buttons side-by-side (`50/50`) on row 1 above a full-width primary button on row 2 (preserving DOM order = visual order, anchoring the primary CTA under the thumb).
  - **Form submit buttons** must live in a proper card footer strip matching other cards, never floating loose below the last input.

## 4. Verification Floor
- Zero horizontal overflow (`scrollWidth <= clientWidth`) at both `390px` and `320px`; wide tables and code/diff blocks scroll strictly inside their own `data-nv-scroll` container.
- Always capture and visually inspect mobile (`390×844`) screenshots of every new or changed card in both Light and Dark modes before reporting done.
