# Taste Card: Chiaroscuro Crimson Editorial
- **Category:** Enterprise & Automotive | **Archetype:** bold-color | **Mode:** dark | **Fonts:** Inter
- **Best For:** luxury automotive & heritage brands, high-contrast black-white editorial with sparse crimson

A luxury-automotive brand whose marketing surfaces read as cinematic editorial. The base canvas is **near-black** (`#181818`) holding pure white display type; white-canvas bands appear only inside specific editorial contexts (preowned listings, pricing...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #181818;
  --taste-surface: #303030;
  --taste-ink: #ffffff;
  --taste-ink-muted: #666666;
  --taste-line: #303030;
  --taste-accent: #da291c;
  --taste-accent-ink: #ffffff;
  --taste-accent-hover: #9d2211;
  --taste-success: #03904a;
  --taste-warning: #f13a2c;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 56px / w500 / lh 1.1 / ls -1.12px
- **display-lg:** `Inter` — 36px / w500 / lh 1.2 / ls -0.36px
- **button:** `Inter` — 14px / w700 / lh 1.0 / ls 1.4px
- **caption:** `Inter` — 12px / w400 / lh 1.4
- **display-mega:** `Inter` — 80px / w500 / lh 1.05 / ls -1.6px
- **display-md:** `Inter` — 26px / w500 / lh 1.5 / ls 0.195px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `6px`, lg: `8px`, xl: `12px`.
- **Full-bleed cinema photography** is the brand's primary depth treatment.
- **Brand red gradient** (`this system-gradient(180deg, #a00c01, #da291c 64%)`): The Rosso Corsa gradient used inside accent bands and CTA hover states.
- **Tokens:** `{spacing.xxxs}` 4px · `{spacing.xxs}` 8px · `{spacing.xs}` 16px · `{spacing.sm}` 24px · `{spacing.md}` 32px · `{spacing.lg}` 48px · `{spacing.xl}` 64px · `{spacing.xxl}`...
- **Section padding:** `{spacing.xxl}` (96px) for major bands; `{spacing.super}` (128px) reserved for hero band depth.

## Do & Avoid
- Reserve `{colors.primary}` (Rosso Corsa) for primary CTAs, the Cavallino mark, and F1 race-position highlights.
- Set every CTA at `{rounded.none}` (0px sharp corners) — the brand's signature precision.
- Render CTA labels in uppercase with 1.4px tracking via `{typography.button}`.
- Pair every hero with a full-bleed cinematic photograph — the photograph IS the depth.
- Use the explicit 8px spacing ladder (`xxxs` through `super`) rather than ad-hoc px values.
