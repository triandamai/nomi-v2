---
name: sora-craft
description: "Read first: Nomi's unified craft rulebook blending Taste Skill, Impeccable, Interface Design, Emil Kowalski, Tactile Design, and DS v4 Interface Craft — Operate/Persuade/Read modes, 14 trade-matched palettes, tactile surface layering, typography, anti-slop copy, and collision-free .pen execution."
license: "MIT / Apache-2.0 (adapted from Leonxlnx/taste-skill, pbakaus/impeccable, Dammyjay93/interface-design, emilkowalski/skills, kosta4a/tactile-design, and Nomi DS v4 Interface Craft)"
source: "Nomi Design Library (taste-skill, impeccable, interface-design, emilkowalski/skills, tactile-design, and nomi-interface-craft)"
---
# Sora Craft: Build With Taste, Precision & Conviction

Read this alongside `styles-index` before proposing directions, and alongside `sora-critique` and `pen-format` before drawing. Decide mode, domain concepts, palette, type, icons, one unmistakable product signature, and real copy BEFORE placing a single node.

## 1. Choose the Mode First (Operate vs. Persuade vs. Read)
- **OPERATE** (*POS, fintech wallets, SaaS dashboards, admin tools, booking/ops apps*):
  - The screen must read immediately as a sharp, usable product of its category: clear navigation (`<= 5` top-level items), scannable work areas, `tabular-nums` on every price/metric/counter, real operational states, and `>= 44px` touch targets.
  - Keep `90-95%` of surfaces crisp neutral (`#FFFFFF` / `#F8F9FA` light; `#09090B` / `#141416` dark), stepping elevation by a few percent lightness within **one** subtle hue family (sidebar shares the canvas + subtle hairline rather than an unrelated color). Separate groups with space, tonal surface shifts, or single-edge hairlines (`{"bottom": 1}`) — **NEVER** wrap every quick-action, service tile, KPI, and row in uniform 1px 4-sided grey boxes ("border soup").
  - The visual world lends **ONLY four things**: typography, committed palette, density, and **one signature move** (e.g., an obsidian balance card, a crisp timeline rail, a quiet live ledger).
- **PERSUADE** (*hospitality, cafes, roasteries, studios, product launches, marketing sites*):
  - The visual world owns the ground, surface material, and editorial rhythm — never a generic white template with one accent sticker.
  - Expose the real primary action in the first viewport (booking slots, menu order, live interactive preview) paired with bespoke `_images/...` imagery.
  - Vary composition across sections (asymmetric editorial lead, full-bleed photo band, hairline ledger, direct action band). Never repeat identical 3-column card grids.
- **READ** (*docs, knowledge bases, specs, changelogs, long-form reading tools*):
  - The frame (masthead, TOC rail, ground, section openers) carries the product's world so covering the logo still tells you whose docs you are reading, while the reading column stays quiet (`65-75ch` measure, crisp anchor hierarchy, generous heading top margin) so nothing competes with prose.

## 2. Deal a Trade-Matched Palette (One Color, One Meaning)
Pick ONE committed palette below (or the user's brand colors). Fill **exactly one primary action per view** with the accent; neutral ink handles active tabs and secondary buttons:

| Palette | Best For | Ground (`bg`) | Surface | Primary Ink | Accent |
|---|---|---:|---:|---:|---:|
| **White Link Blue** | POS, fintech, SaaS, clinic | `#FFFFFF` | `#F4F5F7` | `#111827` | `#1A4BE0` |
| **Cool White Slate** | Clinic, wellness, ops SaaS | `#F7F9FA` | `#ECF0F2` | `#1F3038` | `#0D7480` |
| **Green Mat Chocolate** | Cafe, bakery, roastery, D2C | `#E5E1D8` | `#DAD5CA` | `#2A1D17` | `#456F3A` |
| **Putty Black Teal** | Cafe, workshop, studio | `#DEDAD3` | `#D3CEC6` | `#0A0A0A` | `#256F82` |
| **Olive on Bone** | Restaurant, hospitality, craft | `#ECEBE7` | `#E1DFD9` | `#2A2E1A` | `#38450F` |
| **Cobalt on Sand** | Bakery, studio, culture, retail | `#E6DBC7` | `#DDD0B9` | `#161A26` | `#062B8A` |
| **White Signal Red** | Retail, agency, bold F&B | `#FFFFFF` | `#F2F2F2` | `#0A0A0A` | `#D92B21` |
| **Teal on Paper** | Fintech, wellness, law, clinic | `#F7F9F8` | `#EBF0EE` | `#102A2E` | `#06525C` |
| **Bottle Green Gold** | Editorial dark hospitality, roastery | `#133621` | `#1A4429` | `#F5EFE0` | `#F4D96C` |
| **Warm Black Gold** | Luxury roastery, audio, fintech dark | `#0C0A08` | `#181512` | `#F7F5F0` | `#C9A45A` |
| **Lunar Grey Bronze** | Hardware, AI, fintech dark | `#111111` | `#1C1C1C` | `#F2F2F2` | `#A08672` |
| **Blue-Black Cornflower** | Cloud infra, observability, devtools | `#0A0D14` | `#131824` | `#E9EDF3` | `#5AB9FC` |
| **Charcoal Room Sage** | Observability, analytics, AI dark | `#141615` | `#1F2220` | `#F1F1EF` | `#8FA68E` |
| **Graphite Signal Orange** | Hardware, devtools, telemetry | `#18191B` | `#222427` | `#EFF0F1` | `#FF4A1F` |

- Semantic status colors (`#16A34A` / `#34D399` healthy, `#D97706` / `#F59E0B` warning, `#DC2626` / `#F87171` error) carry operational meaning only, paired with an icon or text label (never color alone).
- Verify WCAG AA contrast (`>= 4.5:1` body, `>= 3:1` display/UI/chart marks) against the **actual surface behind the text** (never put dark hex labels on dark swatches or light text over bright un-scrimmed photos).

## 3. Interface Precision (Concentric Geometry, Tactile Roles, Type & Copy)
- **Concentric radius & tactile controls:** `outer_radius = inner_radius + padding` (up to `24px` padding; e.g., `8px` button inside `6px` padding sits inside a `14px` container). Shadows express elevation; borders express structure. **No grey-filled secondary buttons in light mode** (they read as disabled — use crisp white + subtle ring/shadow). **Rectangles belong to the surface** (page/dialog actions); **round pills belong to content** (filters, copy, inline chips). **Destructive triggers** stay quiet white/secondary with red ink on the page — reserve solid red fill strictly for the final confirm inside a dialog. **Match the neighbor** (sibling controls/cards match height, radius, and padding) and place actions **above** the data they act on. Outline photos at `1px` `rgba(0,0,0,0.1)` (light) or `rgba(255,255,255,0.12)` (dark).
- **Typography & rhythm:** Pick ONE Google Fonts pairing (`Plus Jakarta Sans` / `Inter` + `IBM Plex Mono` for software/fintech; `Fraunces` / `Newsreader` + `Plus Jakarta Sans` for editorial/cafe; `Space Grotesk` + `Inter` + `IBM Plex Mono` for devtools). Max `5-6` size steps, display `>= 2.2x` body, readable floor `>= 12px` captions / `>= 15-16px` mobile body, display line-height `~1.05-1.15` with tight negative tracking (`-0.025em`), body line-height `1.45-1.6`, measure `45-75ch`.
- **Aligned numbers & columns:** Always set `tabularNums: true` and right-align amounts/prices (`+ Rp 150.000`, `- Rp 189.000`) in a fixed or `justifyContent: "space-between"` row with `width: "fill_container"` on the left column so numbers align vertically down every ledger/table!
- **Icons:** Match stroke weight (`1.5-1.75px`) to text weight, align optically (`2px` tighter padding on icon side of icon+label buttons), and use verified Lucide icon names (`qr-code`, `scan-line`, `smartphone`, `wifi`, `gamepad-2`, `shield-check`, `heart-pulse`, `layout-grid`, `percent`, `tag`, `arrow-up-right`, `arrow-down-left`, `plus-circle`, `home`, `clock`, `user`, `bell`, `zap`, `trending-up`, `shopping-bag`, etc.). Never leave empty boxes where an icon belongs.
- **Anti-slop plain copy:** Write in the user's language before drawing. Verb-first buttons (`Top Up`, `Kirim`, `Simpan`), links describe destinations, settings describe the ON state, errors explain how to fix right next to the field. Ban 1st-gen filler (*seamless, elevate, unlock, revolutionary, robust, bespoke*) and 2nd-gen AI tells (calling ourselves *honest, calm, quiet, intentional*, invented fake stats/testimonials, formulaic `"X. Y."` headings). Use authentic Indonesian formatting (`Rp 34.000`, `Rp 4.250.000`, `PPN 11%`, `26 Jul 2026`, `Jl. Braga No. 42, Bandung`) and leave `20-30%` horizontal room for longer Indonesian labels.

## 4. Collision-Free `.pen` Execution & Speed
- **Batch reads & images:** Batch ALL needed `read_design_skill` calls in Turn 1 (including `image-art-direction` if generating visuals, and one matching `pen-format` exemplar); batch ALL `1-3` `generate_image` calls in Turn 2. Wire EVERY `_images/...` asset into visible hero/featured frames (with a dark linear scrim when text sits over it).
- **Zero text collisions, zero top-stuck pills & zero clipping:**
  - On EVERY multi-word paragraph, banner title, subtitle, or card title, ALWAYS set `"textGrowth": "fixed-width"` and `"width": "fill_container"` (or explicit px width) — AND NEVER give a wrapped text node a tiny fixed `height` that forces it to collide into the line below!
  - On EVERY button, filter pill, badge, or single-line row with explicit `height`, ALWAYS set `"alignItems": "center"` (and `"justifyContent": "center"` on centered pills/buttons) so text never sticks to the top edge.
  - On EVERY horizontal row with left label + right price/action (`layout: "horizontal", justifyContent: "space-between"`), ALWAYS set `"gap": 12`, `"alignItems": "center"`, and `"textGrowth": "fixed-width", "width": "fill_container"` on the left text block.
  - Ensure mobile screens (`393x852`) fit cleanly inside their vertical height (`clip: true` on screen root): leave comfortable bottom clearance above the tab bar — and when using a raised center FAB (e.g., Scan QR), reserve `>= 24px` extra clearance above the tab bar top edge (or keep the button flush inside the `64px` bar) so the FAB NEVER touches or slices the last list row!
- **Fast lean v1 + `reusable` refs + `patch_preview`:** Emit `canvas.pen` as **compact JSON with zero indentation** (no leading spaces; one short node per line so braces stay balanced and never corrupt a single giant line). Put `$color-*` tokens + compact design-system strip (with a descriptive frame title, never `"frame"`) + **ONLY the 1 primary screen** in `save_preview` v1 (~6–14 KB). For **>= 3 repeated menu cards, KPI tiles, or ledger rows**, define ONE `"reusable": true` template in the design-system strip and instantiate rows via compact `"type": "ref"` + `"descendants"` overrides (cuts JSON size & wait time ~40–50%). Append additional screens via `patch_preview` (`op: "insert", parent_id: "root"`).
- **Measured real-world references:** For unfamiliar verticals or fresh directions, query `read_design_skill(topic: "search:<vertical mood>")` or browse `taste-references` to pull measured `:root` tokens, numeric craft rules, and Avoid lists from Nomi's Taste Dataset.

## References (Read On Demand When Deep Precision Is Needed)
- `surfaces-and-color` (concentric radii, shadows vs borders, optical alignment, OKLCH/palette ramps, contrast)
- `typography-and-layout` (type scale, line-height/tracking ratios, wrapping/truncation, grouping, edge alignment, translation room)
- `writing-and-a11y` (UI copy patterns, form validation, 44px hit areas, focus rings, non-color error cues)
