# Taste Card: Carbon Enterprise Grid
- **Category:** Media & Consumer | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** IBM Plex Sans
- **Best For:** enterprise software systems, structured 16-column grids, technical precision and disciplined blue

An enterprise-marketing canvas faithful to Carbon Design System: white surfaces, charcoal type, accent Blue (#0f62fe) as the single confident accent, and a deliberately flat-this system aesthetic where corners stay at 0–4px. Type runs this system Plex Sans...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f4f4f4;
  --taste-surface-2: #e0e0e0;
  --taste-ink: #161616;
  --taste-ink-muted: #525252;
  --taste-line: #e0e0e0;
  --taste-accent: #0f62fe;
  --taste-accent-ink: #ffffff;
  --taste-accent-hover: #0050e6;
  --taste-success: #24a148;
  --taste-warning: #f1c21b;
  --taste-danger: #da1e28;
  --taste-sans: 'IBM Plex Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `IBM Plex Sans` — 76px / w300 / lh 1.17 / ls -0.5px
- **display-lg:** `IBM Plex Sans` — 60px / w300 / lh 1.17 / ls -0.4px
- **headline:** `IBM Plex Sans` — 32px / w400 / lh 1.25
- **card-title:** `IBM Plex Sans` — 24px / w400 / lh 1.33
- **body:** `IBM Plex Sans` — 16px / w400 / lh 1.50 / ls 0.16px
- **button:** `IBM Plex Sans` — 14px / w400 / lh 1.29 / ls 0.16px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `6px`, lg: `8px`, pill: `9999px`.
- **Soft blue gradient backdrops** appear behind some hero illustrations — a faint blue-to-white wash that warms the canvas without competing with the headline.
- **No atmospheric depth.** No spotlight cards, no pastel section blocks, no gradient panels.
- **Base unit**: 4px (Carbon's signature 4-pixel grid).
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px ·...

## Do & Avoid
- Use `{rounded.none}` 0px on every CTA, card, input, and container. The flat-this system aesthetic is the brand.
- Pair Plex Sans weight 300 for display sizes (42px+) with weight 400 for body. Resist the urge to bold the headline.
- Reserve `{colors.primary}` accent Blue for primary CTAs, links, focused-input underlines, and CTA banner. Do not use it as a card background or eyebrow color.
- Apply `letter-spacing: 0.16px` to body sizes. It's a Carbon precision detail and part of the typographic voice.
- Use surface change (`canvas` → `surface-1`) and 1px hairlines for card hierarchy. Skip drop shadows.
