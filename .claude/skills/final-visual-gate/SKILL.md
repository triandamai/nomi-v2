---
name: final-visual-gate
description: >-
  Zero-tolerance final visual, alignment, overflow, and interactive QA gate for every UI change.
  MUST be run before finishing any UI task or reporting done. Checks every viewport (1280×800,
  820×1180, 390×844, 320px), both Light and Dark modes, alignment/centering/button coordinates,
  overflow/clipping/squashing, cross-screen component consistency, surface/border contrast, live
  mascot states, and real clicks on every interactive control. Zero tolerance: if anything is off,
  fix it immediately, re-capture, and re-inspect until 0 defects remain.
---

# Final Visual Gate (Zero-Tolerance Final Check)

Run this skill as the **mandatory final check** after every UI, layout, component, dialog, or design-system change — **before reporting done or opening a PR**.

> **Zero tolerance:** Never rationalize a misalignment, clipped row, inconsistent control, squashed box, harsh border, or dead button as "minor". **If anything is off, fix it immediately, re-capture, and visually inspect the new screenshot until 0 defects remain.**

---

## 1. Viewport & Theme Matrix (Mandatory)

Capture and inspect every touched screen, dialog, popover, dropdown, and context menu in:
- **Desktop:** `1280×800` (Light & Dark)
- **Tablet:** `820×1180` (Light or Dark — both if layout adapts at tablet)
- **Mobile:** `390×844` (Light & Dark) + reflow check at `320px` width

---

## 2. Automated DOM Geometry Audit (Run Inside Playwright)

For every captured state, evaluate and assert **zero failures** on all checks below:

1. **Zero horizontal page overflow:**
   `document.documentElement.scrollWidth <= window.innerWidth`
2. **Zero clipped children inside cards/modals/grids:**
   - Every visible modal/dialog fits inside the viewport (`rect.top >= 0 && rect.bottom <= window.innerHeight && rect.left >= 0 && rect.right <= window.innerWidth`).
   - Grid items inside pickers/cards (e.g., shape grids, option lists, footers) are not vertically sliced in half by an arbitrary `max-height` unless intentionally scrollable with clear room.
3. **Zero squashed inputs or controls:**
   - No visible `input`, `textarea`, URL box, or `button` has `rect.height < 28` on desktop or `< 40` on mobile primary actions (catch `flex: 1` inside a flex-column collapsing `height`).
   - Side-by-side inline siblings (e.g., `[ URL box ] [ Copy link ]`, `[ Search ] [ + ]`, `[ Model ] [ @ ] [ Mic ] [ Send ]`) share matching vertical centers (`Math.abs(aCenterY - bCenterY) <= 2`) and compatible heights.
4. **Zero off-screen or z-index-buried popovers/menus:**
   - Every open dropdown, popover, tooltip, and context menu (`[role="menu"]`, `[role="listbox"]`, `[role="dialog"]`) stays completely inside the viewport bounds and is clickable (`document.elementFromPoint(...)` hits the menu/button, NOT a backdrop beneath or above it).
5. **Zero console errors, page errors, or failed 4xx/5xx requests** during normal interaction.

---

## 3. Visual Inspection Checklist (Open EVERY Screenshot via `read_file`)

Never trust DOM numbers alone — open every screenshot and audit ruthlessly:

### A. Position, Centering & Optical Alignment
- **Split / two-column layouts:** Centered content on the right aligns on the **same horizontal optical centerline** as the centered preview/mascot on the left. When a form needs a bottom footer CTA (`Next` / `Make it`), use `grid-template-rows: 1fr auto 1fr` so the form stays dead-center AND the footer stays anchored at the bottom without jumping across steps.
- **Centered topbars:** 3-column headers (`1fr auto 1fr`) keep centered mascot + label dead-center regardless of left/right button widths.
- **No floating or awkward gaps:** No buttons floating mid-air with dead space beside or below them; footers follow `.agents/rules/mobile-adaptive-components.md`.
- **Container breakpoints:** Verify `@container` widths match real container widths (e.g., an `md` `480px` dialog has a `440px` inner body — never put `@container (max-width: 440px)` on a desktop dialog row that should stay horizontal on desktop!).

### B. Surfaces, Borders, Contrast & Theme Parity (Light & Dark)
- **Light AND Dark inspected:** Never assume a Light-mode style works in Dark mode or vice versa.
- **No harsh inverted bubbles or outlines:**
  - User chat bubbles use soft v4 surface tokens (`--nv-surface-2`, `--nv-border`, `--nv-text`), never stark black in Light mode or glaring white in Dark mode.
  - Selected cards/swatches use Nomi soft accent (`--nv-accent-soft` + `--nv-accent`), not harsh `var(--nv-text)` outlines or muddy grey unselected fills.
- **Clean focus states:** Focused composers use the Nomi Aura rim/halo; inner `<textarea>`/`<input>` never draws a stray green focus box.
- **Zero raw hex in `<style>`, zero raw error codes in UI.**

### C. Cross-Screen Consistency
- Identical controls across routes (e.g., Home vs Chat sidebar Search + `+` button + menu, `ModelPicker` trigger + popover + single-row Reasoning segmented control, overlapping horizontal group mascots, live interactive `<Mascot>` animation) MUST share the exact same `$lib/ui/` component and visual styling.
- Zero legacy `$lib/ds/` UI components on v4 routes (only the 3 whitelisted primitives: `Mascot.svelte`, `crew`, `Icon.svelte`).

### D. Copy, Data & Interaction Sanity
- **Click every interactive element** in the live browser: primary/secondary buttons, `+` menu, `···` menu, right-click context menu, Share/Move/Delete dialogs, `@` summon menu, Model picker, step transitions.
- Verify no dead clicks, no duplicate title/subtitle strings (e.g., `Name / Name`), no invalid scope toggles (e.g., `"This reply"` on a whole-chat share), and no truncated critical labels.

---

## 4. Zero-Tolerance Fix Loop

```
Capture all states + run DOM geometry audit
        │
        ▼
Open EVERY screenshot via read_file
        │
        ▼
   Any defect? ── YES ──▶ Fix root cause in code
        │                        │
        │                        ▼
        │               Re-run mechanical gates
        │               (svelte-check + lint + unit)
        │                        │
        │                        ▼
        │               Re-capture affected views ──┐
        │                                           │
        NO ◀────────────────────────────────────────┘
        │
        ▼
Report exact checks run, viewports/themes inspected,
defects caught & fixed, and anything unseen ("unverified").
```

### Stop Condition
You may ONLY report the task complete when:
1. All automated geometry assertions pass (`overflow = false`, `clipped = 0`, `squashed = 0`, `offscreen = 0`, `consoleErrors = 0`).
2. Every inspected screenshot has **0 visual, alignment, contrast, or consistency defects** in both Light and Dark modes.
3. Mechanical gates (`svelte-check`, `ui/lint`, `ds/lint`, relevant unit/E2E tests) are green on the final code.
4. Any viewport/theme not captured is explicitly listed as `"unverified"`.
