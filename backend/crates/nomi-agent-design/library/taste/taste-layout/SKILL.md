---
name: taste-layout
description: "Layout, grids, 4/8px spacing rhythm, proximity over borders, responsive 1440px/390px adaptation, and touch target floors for Nomi apps and websites."
license: "MIT (adapted from Leonxlnx/taste-skill for Nomi)"
source: "Nomi Design Library (adapted from github.com/Leonxlnx/taste-skill)"
---
# Taste Layout & Spacing Rhythm

## MUST
1. **Stick to a 4/8px spacing ladder:** `4, 8, 12, 16, 24, 32, 48, 64, 96`. Never use random `13px`, `19px`, or `37px` gaps.
2. **Respect outer vs. inner spacing (proximity law):**
   - Tightly related items (label + value, title + subtitle): `4-8px`.
   - Sibling items in a list or card group: `12-16px`.
   - Card internal padding: `20-28px` (desktop), `16-20px` (mobile).
   - Between distinct page sections: `56-96px` (web), `24-32px` (apps/dashboards).
3. **Anchor to crisp canvas widths:**
   - Desktop web/app: `1440px` (or `1280px` workspace), horizontal page padding `48-72px` (web) / `24-32px` (app).
   - Mobile: `390px`, horizontal padding `20px`, single-column flow, bottom-reachable primary actions.
4. **Enforce >= 44px touch targets** on mobile buttons, list rows, tabs, and icon triggers (`height >= 44` or `48`).
5. **Avoid border soup:** Keep stroked frames below `35%` of total frames. Prefer tonal surface contrast (`$color-muted` vs `$color-background`) or single-edge hairlines (`{"bottom": 1}`) over 4-sided boxed grids. Never nest a bordered card inside a bordered card.
6. **Vary section geometry on marketing pages:** Alternate rhythm (split hero -> proof/metrics strip -> asymmetric showcase/bento -> structured comparison/pricing -> focused CTA). Never stack three identical 3-column icon-card rows in a row.

## SHOULD
- For operational apps (POS, CRM, dashboards): use a stable two-pane or sidebar + main + inspector split so the user never loses context.
- Align every column edge cleanly; avoid orphan single cards on a 3-column row.

## NEVER
- Never cram a desktop 4-column table sideways onto a `390px` phone frame; convert rows into clean stacked list items.
- Never place more than 5 top-level navigation items in a header bar.

## Out of scope
Exact `.pen` layout properties (`fill_container`, `fit_content`, `layout`) live in `pen-format`.
