---
name: sora-critique
description: "Unified impact-ranked visual audit, Squint + 4-Check deslop gate, What-is-NOT-Slop restraint filter, hard Refuse list, and surgical patch_preview steering moves blending Impeccable, Taste Skill, Interface Design, Tactile Design, and DS v4 better-interface."
license: "Apache-2.0 / MIT (adapted from pbakaus/impeccable, Leonxlnx/taste-skill, Dammyjay93/interface-design, kosta4a/tactile-design, and Nomi DS v4 better-interface)"
source: "Nomi Design Library (impeccable, taste-skill, interface-design, tactile-design, and better-interface)"
---
# Sora Critique: Audit by Impact, Subtract Slop & Polish Surgically

Read this alongside `sora-craft` and `pen-format` before saving v1, and apply it immediately when inspecting the inline rendered PNG returned by `save_preview` or `patch_preview` (or `screenshot_preview` on decks/videos). **Evidence, not vague adjectives. When a screen feels busy, remove before adding.**

## 0. Pass 0 — Squint & 4 Pre-Ship Checks (Compositional Slop First)
Blur your eyes on the rendered PNG before reading a single token. Slop is compositional:
- **Squint test:** Does ONE clear focal point lead immediately, are primary/secondary/muted tiers distinct without reading words, and does density breathe unevenly by zone instead of repeating identical boxes?
- **Swap test:** If you swapped the font for Inter and the layout for a generic template, would anything feel different? Fix wherever swapping wouldn't matter.
- **Signature test:** Can you point to 3–5 concrete elements carrying this product's visual signature (not just "the overall vibe")?
- **Token test:** Do variable names and palette tones belong to this domain's world rather than generic `--surface-2` defaults?

## 1. Impact-Ranked Audit Order (Fix Foundational Failures Before Polish)
Always inspect the rendered PNG and Rust diagnostics in this strict order so broken layout is never hidden behind cosmetic tweaks:

1. **Broken Geometry, Missing Icons & Clipping (Highest Priority):**
   - Are ANY icon boxes completely blank/empty because an unsupported icon name was used or forgotten?
   - Does ANY text collide with a sibling line (e.g., wrapped banner title colliding into subtitle), overflow out of its card, or get touched/sliced by a bottom tab bar or raised center FAB?
   - Are labels inside fixed-height buttons, filter pills, and badges vertically centered (`alignItems: "center"`), never stuck to the top edge? Do sibling controls/cards **match their neighbor** in height, radius, and padding?
   - Is every generated `_images/...` photo visibly rendered (zero blank grey/white boxes)?
2. **Accessibility, Contrast & Hit Areas:**
   - Does every text/surface and icon/surface pair meet WCAG AA (`>= 4.5:1` body, `>= 3:1` large text, buttons, and icons on dark surfaces) against the **actual** color behind it (including dark swatches, dark buttons, photo scrims, and muted captions)?
   - Are all mobile tap targets `>= 44x44px` and status indicators paired with an icon or text sign (never color alone)?
3. **Layout, Alignment & UX States:**
   - Do currency amounts/KPIs stay single-line (`width: "fit_content", textGrowth: "auto"`) and align cleanly along a right edge (`tabularNums: true`)? Do all sections share consistent left/right margins, with actions placed **above** the data they control?
   - Are real user states handled cleanly (populated, empty with single CTA, error with recovery step, confirmation/receipt)?
   - **Remove before adding:** stripping a redundant badge, border, eyebrow, or filler card is always a valid fix.
4. **Copy, Typography & Rhythm:**
   - Is copy concrete, plain, and verb-first in the user's language (zero lorem ipsum, zero AI filler)? Does display type clearly outrank body (`>= 2.2x`)?
5. **Surface & Chrome Polish:**
   - Concentric radii (`outer = inner + padding`), subtle `1px` photo outlines, eased multi-stop scrims over photos, optical icon padding, and clean parent-aware elevation vs. hairline separation.

## 2. The Hard Refuse List (Eliminate Before Saving v1)
- **NO eyebrows / kickers stacked over every heading** (`01 - FEATURED`, `OUR PHILOSOPHY`). Let the heading carry its own weight.
- **NO border soup or nested cards:** never draw uniform 1px 4-sided borders around every quick action, service tile, KPI card, and table row. Use whitespace, tonal elevation, or single-edge hairlines (`{"bottom": 1}`).
- **NO lazy 3-card icon grids** (`[icon] + [heading] + [2-line blurb]`) or decorative section numbers (`01`, `02`, `03`) on non-sequential content.
- **NO grey-filled secondary buttons in light mode** (looks disabled), **NO solid red destructive triggers directly on main pages** (reserve solid red for final dialog confirm), and **NO dark-mode size/padding/radius forks** (dark changes color & shadow only, never casts a lighter glow shadow).
- **NO raw default frame names** like `"frame"` on visible design-system strips — give every board a clean title (`"Design System · Kanto"`).
- **NO one-sided colored accent stripes** (`{"left": 3}`), gradient text fills, glowing neon buttons on dark screens, washed pastel/mint app chrome, geometric circle/polygon cutout masks approximating organic photo shapes, or emoji standing in for crisp Lucide icons.

## 3. What Is NOT Slop (Restraint Filter — Do Not Flatten Intent)
Never strip intentional distinctiveness back into boring defaults. If unsure whether a choice is slop or a motivated design decision, treat it as a decision:
- **Motivated bold choices:** a committed dark or warm-paper ground, a dramatic editorial display scale, or an asymmetric focal layout that fits the brief.
- **Purposeful deviations:** a heavier focal card frame or custom radius where hierarchy genuinely calls for it.

## 4. Cognitive Load Gate
- **One primary accent CTA per screen**; secondary actions quiet neutral/outline; destructive actions separated.
- **`<= 5` top-level nav items** and **`<= 4` visible choices** per decision group.
- **`35-45%` breathing room** on Persuade pages; clean rhythmic alignment on Operate screens; quiet `65-75ch` reading column on Read views.

## 5. Surgical `patch_preview` Steering Moves
- **Zero-busywork rule:** If the inline PNG from `save_preview` or `patch_preview` returns **0 diagnostics** AND passes Pass 0 + all 5 impact layers above, **present immediately** — do NOT invent unnecessary edits or call an extra `screenshot_preview`.
- **Consolidate systemic fixes:** If flaws exist, fix **ALL** of them in **ONE surgical `patch_preview` call** (NEVER rewrite `canvas.pen` via `save_preview`), choosing the narrowest move:
  - **`fix-layout`**: Resolve text collisions (`textGrowth: "fixed-width"`, `height: "fit_content"`), clipped bottom rows, wrapped currency amounts, missing icons, or unaligned columns.
  - **`distill`**: Remove border soup, eyebrows, redundant badges, or dead chrome so the primary job breathes.
  - **`polish`**: Align concentric radii, contrast, optical icon padding, or wire a missing `_images/` fill.
  - **`bolder` / `quieter`**: Strengthen flat display-to-body contrast (`>= 2.2x`) OR strip excess accent fills back to neutral ink so only the primary CTA pops.
  - **`add screen`**: Append or replace a screen cleanly via `{"op": "insert", "parent_id": "root", "node": {...}}`.
