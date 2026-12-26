---
name: sora-critique
description: "Unified render-as-evidence visual audit blending Taste Skill 2.6.0 (image-text, tracking, covered hit-test, 320px reflow, peer comparison), REA-Web ui-review rubric, Impeccable, Tactile Design, What-is-NOT-Slop restraint filter, Hard Refuse list, and surgical patch_preview moves."
license: "Apache-2.0 / MIT (adapted from Leonxlnx/taste-skill v2.6.0, Atharvsinh-codez/REA-Web, pbakaus/impeccable, Dammyjay93/interface-design, kosta4a/tactile-design, and Nomi DS v4 better-interface)"
source: "Nomi Design Library (taste-skill 2.6.0, REA-Web ui-review, impeccable, interface-design, tactile-design, and better-interface)"
---
# Sora Critique: Render-as-Evidence Audit & Surgical Polish

Read `sora-taste` first: judge the idea before the details, and where the two differ it wins. Read this alongside `sora-craft` and `pen-format` before saving v1, and apply it immediately when inspecting the inline rendered PNG returned by `save_preview` or `patch_preview` (or `screenshot_preview` on decks/videos). **The render is the evidence; source nodes or DOM only support it. When a screen feels busy, remove before adding.**

## 0. Render-as-Evidence & Pass 0 (Squint + Taste 2.6 Checks)
Every finding MUST cite **four concrete items**: `(1) criterion or layer`, `(2) findable element/node location`, `(3) viewport width`, and `(4) measured evidence` in the rendered PNG or Rust diagnostics (e.g., `"Label sits 24px from its own field and 8px from the next row at 390px"`—never `"spacing feels tight"`). **Drop taste-only nitpicks** and hypotheticals unanchored to a real node or defect.

Before inspecting details, run Pass 0 on the rendered PNG:
- **Squint & quarter-size test:** Blur your eyes or inspect at quarter size (`25%`). Does ONE clear focal point lead immediately, do primary/secondary/muted tiers separate cleanly, and does scattered copy regroup cleanly into purposeful clusters rather than floating across orphan boxes?
- **Crop-level micro-craft check (Taste 2.6 `craft-checklist.json`):** Zoom into button strips, segmented controls, swatch selectors, and list rows as close-up crops:
  - **Button & pill geometry:** Do sibling tabs/chips share identical `cornerRadius`, `height`, and symmetric left/right padding (`fit_content`)? Do segmented controls obey exact `inner_radius = outer_radius - padding`? Does text sit optically centered vertically?
  - **Link underlines & swatches:** Do underlined links hug the text baseline (`height: "fit_content"`, `padding: [0, 0, 2, 0]`) instead of floating `8–12px` below? Do active and inactive color swatches share identical outer footprints with symmetric ring padding?
  - **Column edge alignment:** Do right-column prices (`Rp 350.000`, `Rp 1.250.000`) snap to one laser-straight vertical right edge across selected and unselected rows, and do row titles align cleanly without awkward icon-indent jitter?
  - **Clean photography:** Are product/menu photos 100% free of corner quantity or category badges? Ask *"what in this zoomed crop reads cheaper?"* and fix it first.
- **Peer comparison:** Compare the weakest rendered view or section against a matching `taste-references` card or top peer in the same trade. Fix the real gap (hierarchy, density, crop, or restraint), not surface decoration.
- **Swap & signature check:** Can you name 3–5 concrete elements carrying this product's visual signature (typography, committed material palette, density, signature move) rather than generic defaults?

## 1. Impact-Ranked Audit Order (Fix Earliest Diverging Band First)
Inspect the rendered PNG and diagnostics in strict priority order, fixing the **earliest diverging band** (first broken band in reading order or highest-impact foundational layer) before polishing later sections:

1. **Broken Geometry, `covered` Hit-Tests, Missing Icons & Clipping (Blocking):**
   - **`covered` hit-test check:** Does any floating FAB, sticky tab bar, badge, or sibling frame cover or overlap a clickable button, input, or text row?
   - **Missing icons, `_images/` & clipart substitution:** Are any icon boxes blank because an unsupported icon name was used, any generated `_images/...` frames empty, or any F&B/product/portrait photo slot filled with flat vector clipart or radial-gradient dots instead of real `_images/...` photography?
   - **Edges and room (`space-and-boxes`):** Does anything inside a box touch its edge, or the edge of a phone screen? Is a list squeezed to less than two rows, or the main button out of view on a low screen?
   - **Collisions & centering:** Does any wrapped text collide into the line below, overflow its card, or get sliced by a bottom bar? Are labels inside fixed-height buttons/pills vertically centered (`alignItems: "center"`), and do sibling controls match height, radius, and padding?
2. **`image-text`, Contrast, `320px` Reflow & Hit Areas (Blocking / Should-Fix):**
   - **`image-text` check:** Does text over photography sit on an eased dark scrim (`>= 0.72` at text edge) or solid chip meeting WCAG AA (`>= 4.5:1` body, `>= 3:1` display/UI/icons) against the **actual** background behind it? Does photo lighting match the ground, and stay separate from illustration?
   - **`320px` reflow & large-font check:** Does the mobile layout reflow cleanly down to `320px` and larger type without horizontal bleed, squashed `flex-shrink: 0` avatars, or overlapping columns?
   - **Targets & non-color cues:** Are mobile tap targets `>= 44x44px` (`>= 8px` gap) and status colors paired with an icon, sign, or word?
3. **`tracking`, Typography, Alignment & Dashboard Evidence (Should-Fix):**
   - **`tracking` & clearance check:** Did wide headlines adjust container width and line breaks *before* tightening tracking? Do stacked lines clear accents and descenders without clipping? Is top-level nav near `16px` at native spacing?
   - **Aligned numbers & live reconciliation:** Are prices/KPIs single-line (`tabularNums: true`) aligned along a clean right edge, with actions placed **above** the data they control, answers paired with evidence, and filtered totals reconciled?
   - **Real states:** Are populated, empty (with single CTA), blocked/error (with what changed + smallest fix), and confirmation states legible? **Remove before adding.**
4. **Copy, Claims & Surface Polish (Note / Polish):**
   - **3-second opening & truth check:** Does the opening name the subject + one fact the photo cannot tell within 3 seconds, with 2–4 word verb+object buttons (`"Send"` sends), price/terms kept outside buttons, labeled demos/samples, and zero invented claims/timings/urgency?
   - Concentric radii (`outer = inner + padding`), `1px` photo outlines, one-color icons, optical icon padding, and parent-aware step-shift elevation.

## 2. The Refuse List (Eliminate Before Saving v1)
A look on this list may stay when the brand or the idea asks for that exact one and you can name that reason. Defects have no excuse: clipping, overlap, weak contrast, filler text, sample-data leaks and clipart in a photo slot.
- **Without a reason from the idea: NO eyebrows / kickers** (`01 - FEATURED`, `OUR PHILOSOPHY`), **NO `01/02/03` decorative numbers**, **NO uppercase mono labels**, **NO routine arrows** tacked onto every button/link, **NO repeated giant brand names**, **NO invented monogram marks**, and **NO accent italics** in headlines.
- **NO border soup or lazy 3-card icon trios:** Never wrap every tile, KPI, and row in 4-sided grey boxes (use space, or one line under the row), and never repeat `[icon] + [heading] + [2-line blurb]` trios.
- **NO preset purple, neon glow, or muddy cream chrome:** Pull color from real material or light, reserve cream strictly for visible surfaces, keep icons one-color, and use serif type when the brand or the idea asks for it.
- **NO grey-filled secondary buttons in light mode**, **NO solid red destructive triggers on main pages** (reserve solid red for final dialog confirm), and **NO dark-mode padding/radius forks** (dark changes color & black shadow only, never lighter glow shadows).
- **NO one-sided accent stripes** (a thick coloured line on one side of a card), **NO gradient text fills**, **NO geometric cutouts** over organic photos, and **NO emoji** standing in for Lucide icons.
- **NO made-up status:** `Live`, `Online`, `New` or `AI` pills and blinking dots that report nothing real. A status shows a real state, as plain text with a still dot at most.
- **NO vector clipart in photo slots, NO redundant pills on product photos & NO sample-data leaks:** Never substitute geometric vector drawings for F&B/product/portrait photography, never stamp redundant category badges on clean product tiles, never drop Y-axis ticks or inject off-domain indigo bars on neutral dark observability charts, and never leak `"Sample telemetry"` or `"Contoh data"` disclaimers.
- **NO sparkle/paperclip clichés, initials avatars, shadowed prompt bars, or noisy nav counts:** Skip AI sparkle icons, flat 2-letter monogram circles (`NK`/`RP`), drop shadows on prompt/composer bars, vertical dividers between adjacent options, borders on tiny badges/avatars, floating muted helper sentences outside containers, and `Instrument Serif`.

## 3. What Is NOT Slop (Restraint Filter — Do Not Flatten Intent)
Never strip intentional distinctiveness back into generic templates. If unsure whether a choice is slop or a motivated design decision, treat it as a decision:
- **Motivated bold choices:** a committed dark or warm-paper ground, a dramatic editorial display scale, or an asymmetric focal layout that fits the brief.
- **Purposeful deviations:** a heavier focal card frame, custom radius, or supplied brand serif where hierarchy genuinely calls for it.

## 4. Cognitive Load Gate
- **One primary accent CTA per screen**; secondary actions quiet neutral/outline; destructive actions separated.
- **`<= 5` top-level nav items** and **`<= 4` visible choices** per decision group; dashboards start inside the task with no marketing section quota.
- **`35-45%` breathing room** on Persuade pages; rhythmic alignment on Operate screens; quiet `45-75ch` reading column on Read views.

## 5. Surgical `patch_preview` Steering Moves
- **Zero-busywork rule:** If the inline PNG from `save_preview` or `patch_preview` returns **0 diagnostics** AND passes Pass 0 + all audit layers above, **present immediately**—do NOT invent taste-only edits or call an extra `screenshot_preview`.
- **Consolidate systemic fixes:** Fix the earliest diverging band and all remaining measured defects in **ONE surgical `patch_preview` call** (never rewrite `canvas.pen` via `save_preview`):
  - **`fix-layout`**: Resolve `covered` hit-tests, `320px` reflow overflows, text collisions (`textGrowth: "fixed-width"`, `height: "fit_content"`), clipped bottom rows, wrapped currency amounts, missing icons, or unaligned columns.
  - **`distill`**: Strip border soup, and any eyebrows, `01/02` chrome, uppercase mono labels, decorative badges, or card trios the idea doesn't ask for, so the primary task breathes.
  - **`polish`**: Give design-system strips a descriptive name (never the raw default `"frame"`), and fix `image-text` scrims/contrast, `tracking` width-first breaks, concentric radii, optical icon padding, one-color icons, or missing `_images/` fills.
  - **`bolder` / `quieter`**: Strengthen flat display-to-body contrast (`>= 2.2x`) OR strip excess accent/glow back to neutral ink so only the primary CTA pops.
  - **`add screen`**: Append or replace a screen cleanly via `{"op": "insert", "parent_id": "root", "node": {...}}`.

## 6. Bucket Sorting, Probes, Edge Cases & Verdict (`ui-review`)
- **Sort findings into 4 buckets:** `blocking` (broken geometry, `covered` hit-test, missing data/icon, failing contrast, overflow), `should-fix` (alignment, tracking, hierarchy, missing edge state), `note` (minor polish), or `dismissed` (taste-only preference with one-line reason). Order write-data/checkout/action surfaces first.
- **Fix-as-a-check statements:** Write every fix as a testable condition (`"Fix card-price at 320px so Rp 128.450.000 stays on 1 line with >= 8px gap"`), never vague advice (`"fix spacing"`). Frame inferred findings as the check that settles them; any inferred `blocking` item makes the verdict `no, pending <check>`.
- **Input responsiveness vs. focus rings:** Never claim input responsiveness passes from a screenshot (requires a measured live probe, Event Timing `< 100ms`). Verify focus rings visually after real `Tab` presses (`:has(:focus-visible)` containers can hide outlines on child checks).
- **Motion & edge-case sweep:** Inspect animated states halfway and in reverse (`prefers-reduced-motion: reduce` goes straight to the result). Check long Indonesian labels, `0` items/empty, loading, error, missing fields, and extreme Rupiah totals (`Rp 128.450.000`).
- **Close with verdict + `Coverage:` line:** Ship line (`Ready to ship: yes | yes, with fixes | no | no, pending <check>`), then `Coverage:` naming frames/routes, widths (`320px`/`390px`/`1280px`/`1440px`), themes, and probes checked vs. unverified.
