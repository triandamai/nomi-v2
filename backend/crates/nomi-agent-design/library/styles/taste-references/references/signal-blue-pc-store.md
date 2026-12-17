# Taste Card: Signal Blue PC Store
- **Category:** Media & Consumer | **Archetype:** bento-product | **Mode:** light | **Fonts:** Plus Jakarta Sans
- **Best For:** computer & hardware catalogs, crisp white product grids, geometric display and blue CTAs

An inspired interpretation of this design language — a white-paper enterprise-consumer system anchored by this system Electric Blue (`#024ad8`) as the lone signal CTA, near-black ink (`#1a1a1a`) for headlines, geometric Forma-DJR sans throughout, and...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #1a1a1a;
  --taste-ink-muted: #e8e8e8;
  --taste-line: #e8e8e8;
  --taste-accent: #024ad8;
  --taste-accent-ink: #ffffff;
  --taste-danger: #b3262b;
  --taste-primary-bright: #296ef9;
  --taste-primary-deep: #0e3191;
  --taste-primary-soft: #c9e0fc;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 4px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Plus Jakarta Sans` — 56px / w500 / lh 1.0
- **display-lg:** `Plus Jakarta Sans` — 44px / w500 / lh 1.0
- **display-xxl:** `Plus Jakarta Sans` — 72px / w500 / lh 1.0
- **display-md:** `Plus Jakarta Sans` — 32px / w500 / lh 1.0
- **display-sm:** `Plus Jakarta Sans` — 24px / w500 / lh 1.17
- **display-xs:** `Plus Jakarta Sans` — 20px / w500 / lh 1.0

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `3px`, md: `4px`, lg: `8px`, xl: `16px`.
- **Base unit**: 8px. Smaller half-step at 4px. The scale is gentle — most card padding lands at 16px or 24px; section gap at 80px.
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 20px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px ·...
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-md}` (uppercase, 0.7px tracking), padding `{spacing.sm} {spacing.xl}` (12 × 24), height 44px, rounded...
- Pressed state `button-primary-pressed` — background `{colors.primary-deep}`, same text

## Do & Avoid
- Reserve `{colors.primary}` for the primary CTA, link color, and `chevron-decoration` motif — at most twice per viewport
- Set every headline in Plus Jakarta Sans at weight 500 with line-height 1.0 — resist the urge to bump weight at hero scale
- Use `{rounded.xl}` (16px) for cards and photo frames; `{rounded.md}` (4px) for buttons and inputs — keep the two-tier split sharp
- Pair white `{colors.canvas}` body bands with `{colors.cloud}` (`#f7f7f7`) alternating bands; let the gray do the breathing
- Close every page rhythm with a dark-navy `{colors.ink}` slab — the "How can we help?" prelude + footer
