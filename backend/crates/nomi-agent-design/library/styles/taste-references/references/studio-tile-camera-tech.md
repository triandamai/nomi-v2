# Taste Card: Studio Tile Camera Tech
- **Category:** Media & Consumer | **Archetype:** bento-product | **Mode:** light | **Fonts:** Open Sans
- **Best For:** hardware & camera stores, studio product tiles, tight technical specs and blue action pills

An analysis of this design language — a product-photography showroom for drones and cameras, where full-bleed studio renders sit in this system, gutter-separated tiles on a white canvas, every action is a rounded pill in a single engineering blue, type is...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f6f8f9;
  --taste-surface-2: #deeafd;
  --taste-ink: #1890ff;
  --taste-ink-muted: #f5f5f5;
  --taste-line: #414141;
  --taste-accent: #0070d5;
  --taste-accent-ink: #ffffff;
  --taste-danger: #f5222d;
  --taste-store-blue: #0060ef;
  --taste-sans: 'Open Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Open Sans` — 48px / w600 / lh 1.08 / ls -1.44px
- **display:** `Open Sans` — 40px / w600 / lh 1.2 / ls -1.2px
- **body:** `Open Sans` — 16px / w400 / lh 1.5 / ls -0.32px
- **ui:** `Open Sans` — 14px / w400 / lh 1.43 / ls -0.28px
- **button:** `Open Sans` — 16px / w400 / lh 1.25 / ls -0.32px
- **caption:** `Open Sans` — 12px / w400 / lh 1.33 / ls -0.24px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, xl: `60px`, xxl: `64px`, pill: `100px`.
- **Base unit**: 4px, mostly in 8px steps.
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 20px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px ·...
- Background `{colors.announce}`, text `{colors.ink}` in `{typography.ui}`, a `text-link` ("Shop Now ›") and a close icon.
- Transparent, white `{typography.nav}` labels, 64px tall; logo left, category links, then search, account, `region-pill` and `button-store-pill` at right.

## Do & Avoid
- Let product photography fill this system, gutter-separated tiles; keep text centred above the render.
- Use `{colors.primary}` (brand site) or `{colors.store-blue}` (store) for every primary action, always as a pill.
- Pair a filled blue pill with a 1px `{colors.ink}` outline pill for the secondary action.
- Use white `button-hero-this system` pills over dark hero photography.
- Set all text in Open Sans with slight negative tracking, and use the ink opacity steps (`{colors.ink}`, `{colors.ink-secondary}`, `{colors.ink-tertiary}`) for hierarchy.
