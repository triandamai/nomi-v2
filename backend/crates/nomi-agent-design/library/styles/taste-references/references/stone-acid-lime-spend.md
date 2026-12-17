# Taste Card: Stone Acid Lime Spend
- **Category:** Fintech & Commerce | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Inter
- **Best For:** corporate spend management, accounting dashboards, crisp white/stone with acid-lime primary

An analysis of this design language — a quiet, near-monochrome finance system on white and warm stone surfaces, set entirely in one regular-weight grotesque, where a single acid-lime fill marks every primary action and a charcoal fill marks every secondary...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #dfdddb;
  --taste-ink: #0c0a08;
  --taste-ink-muted: #6d6c6b;
  --taste-line: #d2cecb;
  --taste-accent: #e4f222;
  --taste-accent-ink: #0c0a08;
  --taste-canvas-soft: #f4f2f0;
  --taste-hairline-soft: #e5e7eb;
  --taste-charcoal: #1a1919;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 64px / w400 / lh 64px
- **body:** `Inter` — 16px / w400 / lh 24px
- **heading-xl:** `Inter` — 48px / w400 / lh 50px
- **heading-lg:** `Inter` — 40px / w400 / lh 42px
- **heading-md:** `Inter` — 28px / w400 / lh 32px
- **heading-sm:** `Inter` — 24px / w400 / lh 28px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `10px`, xl: `12px`.
- **Base unit**: 8px, with 4px and 12px half-steps.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 20px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.block}`...
- Background `{colors.primary}`, label `{colors.on-primary}`, type `{typography.body}`, rounded `{rounded.sm}`, padding 0 20px, 42px tall.
- Same fill as `button-primary`, rounded `{rounded.md}`, 52px tall.

## Do & Avoid
- Use `{colors.primary}` only as the fill of the main action on a surface, or to mark the featured pricing tier.
- Pair every lime action with a charcoal or stone alternative, never with a second lime button.
- Keep all text at weight 400 and build emphasis with size and the ink / muted split.
- Group content on `{colors.canvas-soft}` cards at `{rounded.xl}` instead of shadows.
- Keep buttons and inputs at `{rounded.sm}`; reserve `{rounded.md}` for the large hero CTA and pricing tiers.
