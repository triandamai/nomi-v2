---
name: final-visual-gate
description: >-
  Zero-tolerance final visual, alignment, overflow, responsiveness, and interactive QA gate for every UI change.
  MUST be run before finishing any UI task or reporting done. Checks every viewport (1280×800,
  820×1180, 390×844, 320px including 20px/32px large-font reflow), both Light and Dark modes,
  alignment/centering/button coordinates, overflow/clipping/squashing, cross-screen component consistency,
  surface/border contrast, live mascot states, real pointer clicks, real Tab :has(:focus-visible) captures,
  Event Timing API (< 100ms) responsiveness, and ui-review render-as-evidence findings with a mandatory
  Coverage: footer. Zero tolerance: if anything is off, fix it immediately, re-capture, and re-inspect
  until 0 defects remain.
---

# Final Visual Gate (Zero-Tolerance Final Check)

Run this skill as the **mandatory final check** after every UI, layout, component, dialog, or design-system change — **before reporting done or opening a PR**.

> **The render is the evidence.** A DOM dump or source code snippet only supports it.
> **Zero tolerance:** Never rationalize a misalignment, clipped row, inconsistent control, squashed box, harsh border, delayed press, or dead button as "minor". **If anything is off, fix it immediately, re-capture, and visually inspect the new screenshot until 0 defects remain.**

---

## 1. Viewport & Theme Matrix (Mandatory)

Capture and inspect every touched screen, dialog, popover, dropdown, and context menu in:
- **Desktop:** `1280×800` (Light & Dark)
- **Tablet:** `820×1180` (Light or Dark — both if layout adapts at tablet)
- **Mobile:** `390×844` (Light & Dark)
- **Narrow & Large-Font Reflow:** `320px` width at standard sizing AND with `20px` body / `32px` heading text scaling (simulating 200% zoom / OS large text)

---

## 2. Automated DOM Geometry & Browser Probes (Run Inside Playwright)

For every captured state, evaluate and assert **zero failures** on all checks below:

1. **Zero horizontal page overflow:**
   `document.documentElement.scrollWidth <= window.innerWidth`
2. **Zero clipped children inside cards/modals/grids:**
   - Every visible modal/dialog fits inside the viewport (`rect.top >= 0 && rect.bottom <= window.innerHeight && rect.left >= 0 && rect.right <= window.innerWidth`).
   - Grid items inside pickers/cards (e.g., shape grids, option lists, footers) are not vertically sliced in half by an arbitrary `max-height` unless intentionally scrollable with clear room.
3. **Zero squashed inputs or controls:**
   - No visible `input`, `textarea`, URL box, or `button` has `rect.height < 28` on desktop or `< 44` on mobile primary actions (`>= 44px` on `@container (max-width: 440px)` footers; catch `flex: 1` inside a flex-column collapsing `height`).
   - Side-by-side inline siblings (e.g., `[ URL box ] [ Copy link ]`, `[ Search ] [ + ]`, `[ Model ] [ @ ] [ Mic ] [ Send ]`) share matching vertical centers (`Math.abs(aCenterY - bCenterY) <= 2`) and compatible heights.
4. **Zero off-screen or z-index-buried popovers/menus:**
   - Every open dropdown, popover, tooltip, and context menu (`[role="menu"]`, `[role="listbox"]`, `[role="dialog"]`) stays completely inside the viewport bounds and is clickable (`document.elementFromPoint(...)` hits the menu/button, NOT a backdrop beneath or above it).
5. **Zero console errors, page errors, or failed 4xx/5xx requests** during normal interaction.
6. **Event Timing API responsiveness (`< 100ms`):**
   - Measure real pointer/key interactions (`pointerdown`, `keydown`, `click`) via a `PerformanceObserver` listening for `event` entries (`durationThreshold: 0` or `16`). Every press must deliver feedback with `entry.duration < 100` ms, and nothing may wait on an in-flight animation before accepting the next input.
   - **Never judge responsiveness from a static screenshot** — responsiveness passes only with a measured probe (otherwise record `trap/press-delayed` or `trap/motion-blocks-input`).
7. **Real `Tab` traversal & `:has(:focus-visible)` capture:**
   - Traverse every interactive control using real `page.keyboard.press('Tab')` (never synthetic `.focus()`) and **capture screenshots** of focused states.
   - Verify the focus ring visually in the screenshot, because wrappers styled with `:has(:focus-visible)` leave the focused child element reporting `outline: none` in computed styles.
8. **`320px` large-font reflow check (`20px`/`32px` wrapping & price splits):**
   - At `320px` width with `20px` body / `32px` heading sizing, assert `document.documentElement.scrollWidth <= 320`, zero overlapping or clipped headings/buttons, wrapped inline links stay flush, and currency/amount strings (e.g., `Rp 249.000`) or paired units do not split mid-price across lines or overflow.

---

## 3. Visual Inspection Checklist (Open EVERY Screenshot via `read_file`)

Never trust DOM numbers alone — open every screenshot and audit ruthlessly:

### A. Position, Centering & Optical Alignment
- **Split / two-column layouts:** Centered content on the right aligns on the **same horizontal optical centerline** as the centered preview/mascot on the left. When a form needs a bottom footer CTA (`Next` / `Make it`), use `grid-template-rows: 1fr auto 1fr` so the form stays dead-center AND the footer stays anchored at the bottom without jumping across steps.
- **Centered topbars:** 3-column headers (`1fr auto 1fr`) keep centered mascot + label dead-center regardless of left/right button widths.
- **No floating or awkward gaps:** No buttons floating mid-air with dead space beside or below them; footers follow `.claude/rules/mobile-adaptive-components.md`.
- **Container breakpoints:** Verify `@container` widths match real container widths (e.g., an `md` `480px` dialog has a `440px` inner body — never put `@container (max-width: 440px)` on a desktop dialog row that should stay horizontal on desktop!).

### B. Surfaces, Borders, Contrast & Theme Parity (Light & Dark)
- **Light AND Dark inspected:** Never assume a Light-mode style works in Dark mode or vice versa.
- **No harsh inverted bubbles or outlines:**
  - User chat bubbles use soft v4 surface tokens (`--nv-surface-2`, `--nv-border`, `--nv-text`), never stark black in Light mode or glaring white in Dark mode.
  - Selected cards/swatches use Nomi soft accent (`--nv-accent-soft` + `--nv-accent`), not harsh `var(--nv-text)` outlines or muddy grey unselected fills.
  - Light mode marketing/Aura frames stay crisp pure white (`oklch(1 0 0)` / `--nv-surface`) + hairline borders; mobile slide-push drawers keep `scale(1)`, zero scrim, zero edge shadow.
- **Clean focus states:** Focused composers use the Nomi Aura rim/halo; inner `<textarea>`/`<input>` never draws a stray green focus box.
- **Zero raw hex in `<style>`, zero raw error codes in UI.**

### C. Cross-Screen Consistency
- Identical controls across routes (e.g., Home vs Chat sidebar Search + `+` button + menu, `ModelPicker` trigger + popover + single-row Reasoning segmented control, overlapping horizontal group mascots, live interactive `<Mascot>` animation) MUST share the exact same `$lib/ui/` component and visual styling.
- Zero legacy `$lib/ds/` UI components on v4 routes (only the 3 whitelisted primitives: `Mascot.svelte`, `crew`, `Icon.svelte`).

### D. Copy, Data & Interaction Sanity
- **Click every interactive element** in the live browser with real pointer clicks (`locator.click()` / `page.mouse.click()`): primary/secondary buttons, `+` menu, `···` menu, right-click context menu, Share/Move/Delete dialogs, `@` summon menu, Model picker, step transitions, and interactive showcases.
- Verify no dead clicks, Crew/Kru terminology (never "Agent" or "Agents" in user-facing copy), no duplicate title/subtitle strings (e.g., `Name / Name`), no invalid scope toggles (e.g., `"This reply"` on a whole-chat share), no truncated critical labels, and reconciled filtered totals where totals appear.

---

## 4. Render-as-Evidence Finding Format & Filtering (`ui-review`)

Every defect logged during the gate (prior to fixing) MUST follow this exact 5-part format:

1. **Criterion:** Cite the exact `ui-review` criterion number/name (`Criterion 1–13`) or Nomi rule ID (`DESIGN.md` / `nomi-design-taste` / `nomi-interface-craft`).
2. **Element (role & accessible name + capture):** e.g., `button 'Save changes' (settings-390-dark.png)`.
3. **Width(s):** Exact viewport(s) where observed (e.g., `390px`, `320px @ 20px/32px`).
4. **Measured evidence:** Exact pixel/ms/overflow measurement or visible screenshot proof — never vague taste phrasing (*wrong:* `"spacing feels tight"`; *right:* `"Label sits 24px from its field and 8px from the next field (Criterion 4, settings-390-light.png)"`).
5. **Failing-check fix:** Write the fix as an assertion that fails on the current build (e.g., `Fix Enter in Email field so it sends 1 POST without dismissing dialog`).

- **Drop taste-only nitpicks:** Any subjective preference with no supporting criterion, Nomi rule, or measured render defect is dropped (excluded from actionable findings).
- **Evidence tags (`Observed` / `Inferred` / `Substituted`):** Mark any inferred risk with the exact check that settles it (`pending <check>`).

---

## 5. Zero-Tolerance Fix Loop & Mandatory `Coverage:` Footer

```text
Capture all states + run DOM geometry & Event Timing / Tab / 320px probes
        │
        ▼
Open EVERY screenshot via read_file (including Tab focus & 320px 20px/32px)
        │
        ▼
   Any defect? ── YES ──▶ Log 5-part finding -> Fix root cause in code
        │                        │
        │                        ▼
        │               Re-run mechanical gates
        │               (svelte-check + lint + unit)
        │                        │
        │                        ▼
        │               Re-capture & re-probe affected views ──┐
        │                                                     │
        NO ◀──────────────────────────────────────────────────┘
        │
        ▼
Report exact checks + exit codes, defects caught & fixed, and mandatory Coverage: footer.
```

### Stop Condition
You may ONLY report the task complete when:
1. All automated geometry & browser probes pass (`overflow = false`, `clipped = 0`, `squashed = 0`, `offscreen = 0`, `consoleErrors = 0`, `eventTimingMaxMs < 100`, `tabFocusRingVisible = true`, `reflow320LargeFont = pass`).
2. Every inspected screenshot has **0 visual, alignment, contrast, or consistency defects** in both Light and Dark modes.
3. Mechanical gates (`svelte-check`, `ui/lint`, `ds/lint`, relevant unit/E2E tests) are green on the final code.
4. The final report ends with the mandatory `Coverage:` footer listing exact routes, widths, themes, and probes measured, followed by anything not run as `unverified`:

```text
Coverage: routes=[...]; widths=[1280, 820, 390, 320@20px/32px]; themes=[light, dark]; probes=[geometry, event-timing<100ms, tab-focus-capture, pointer-clicks, reduced-motion]; unverified=[none | ...].
```
