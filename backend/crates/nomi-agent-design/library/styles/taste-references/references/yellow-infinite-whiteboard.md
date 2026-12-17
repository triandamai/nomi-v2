# Taste Card: Yellow Infinite Whiteboard
- **Category:** Design & Creative | **Archetype:** bold-color | **Mode:** light | **Fonts:** Inter
- **Best For:** visual collaboration boards, workshop apps, crisp white canvas with energetic yellow CTA

This system presents itself as the AI-powered visual workspace through a confident, almost playful brand voice — anchored by its signature canary yellow ({colors.brand-yellow}) wordmark over white canvas, broken open by colorful pastel feature tints (rose,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f8fa;
  --taste-ink: #fde0f0;
  --taste-ink-muted: #555a6a;
  --taste-line: #e0e2e8;
  --taste-accent: #1c1c1e;
  --taste-accent-ink: #ffffff;
  --taste-success: #00b473;
  --taste-brand-yellow: #ffd02f;
  --taste-brand-yellow-deep: #fcb900;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter` — 60px / w500 / lh 1.10 / ls -1.5px
- **heading-1:** `Inter` — 48px / w500 / lh 1.15 / ls -1px
- **heading-2:** `Inter` — 36px / w500 / lh 1.20 / ls -0.5px
- **caption:** `Inter` — 13px / w400 / lh 1.40
- **hero-display:** `Inter` — 80px / w500 / lh 1.05 / ls -2px
- **heading-3:** `Inter` — 28px / w500 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `20px`.
- The atmospheric depth on this system hero comes from the live-product-board mockup illustrations — sticky notes layered at z-offsets, color-block tints behind whiteboard frames
- Pastel feature cards carry their own visual weight via saturated background color
- **Base unit**: 4px (8px primary increment)
- **Tokens**: `{spacing.xxs}` (4px) · `{spacing.xs}` (8px) · `{spacing.sm}` (12px) · `{spacing.md}` (16px) · `{spacing.lg}` (20px) · `{spacing.xl}` (24px) · `{spacing.xxl}` (32px) ·...

## Do & Avoid
- Reserve `{colors.brand-yellow}` for the wordmark, top promo banner, and "yellow tag" chips
- Use `{colors.primary}` (black) as the dominant CTA on all surfaces
- Pair pastel feature cards (yellow, rose, coral, teal) with white feature cards in the same viewport
- Apply `{rounded.full}` to every button, every pill tab, every status badge
- Apply `{rounded.xxxl}` (28px) to pastel feature cards
