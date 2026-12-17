# Taste Card: Multi-Color Canvas Tool
- **Category:** Design & Creative | **Archetype:** bold-color | **Mode:** light | **Fonts:** Inter
- **Best For:** collaborative design tools, multiplayer editors, crisp geometric UI with playful color accents

A confident black-and-white editorial frame interrupted by oversized, hand-cut pastel color blocks. The marketing canvas is rigorously monochrome — figmaSans variable type, pure white surfaces, pure black ink, pill-shaped CTAs — while each story section...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f5;
  --taste-ink: #000000;
  --taste-line: #e6e6e6;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-success: #1ea64a;
  --taste-hairline-soft: #f1f1f1;
  --taste-block-lime: #dceeb1;
  --taste-block-lilac: #c5b0f4;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 86px / w340 / lh 1.00 / ls -1.72px
- **display-lg:** `Inter` — 64px / w340 / lh 1.10 / ls -0.96px
- **headline:** `Inter` — 26px / w540 / lh 1.35 / ls -0.26px
- **card-title:** `Inter` — 24px / w700 / lh 1.45
- **body:** `Inter` — 18px / w320 / lh 1.45 / ls -0.26px
- **button:** `Inter` — 20px / w480 / lh 1.40 / ls -0.10px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `2px`, sm: `6px`, md: `8px`, lg: `24px`, xl: `32px`, pill: `50px`.
- **Color-block sections** are the primary depth device. The change from white canvas to lime / lavender / cream is the section break.
- **Sticky-note style component thumbnails** in FigJam — slightly off-axis pastel rectangles arranged like notes on a board — read as collage, not card-stack.
- **Tokens (front matter)**: `{spacing.hair}` 1px · `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px ·...
- Section interior padding: `{spacing.xxl}` (48px) on color-block sections.

## Do & Avoid
- Reserve `{colors.primary}` for genuine primary CTAs and selected states (e.g., `pricing-tab-selected`). Don't use it as a decorative accent.
- When introducing a story section, choose **one** color block from the `{colors.block-*}` family and let it span full content width with `{rounded.lg}` corners and `{spacing.xxl}`...
- Keep type in `figmaSans` at variable weights — pick from 320, 330, 340, 480, 540, 700 to express hierarchy. Avoid intermediate weights outside this set.
- Use `figmaMono` only for eyebrows and captions, always uppercase, with the documented positive letter-spacing.
- Compose every CTA as a pill (`{rounded.pill}`) and every icon button as a circle (`{rounded.full}`).
