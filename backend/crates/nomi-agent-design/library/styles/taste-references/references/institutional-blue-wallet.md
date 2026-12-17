# Taste Card: Institutional Blue Wallet
- **Category:** Fintech & Commerce | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter Tight, Inter
- **Best For:** digital asset wallets, institutional fintech onboarding, clean white with trust blue

An institutional-grade crypto exchange whose marketing surfaces read like a quietly-confident financial-services brand. The base canvas is pure white; accent Blue (`#0052ff`) is the single brand voltage, used scarcely on primary CTAs, signature glyphs, and...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f7;
  --taste-ink: #0a0b0d;
  --taste-ink-muted: #7c828a;
  --taste-line: #dee1e6;
  --taste-accent: #0052ff;
  --taste-accent-ink: #ffffff;
  --taste-primary-active: #003ecc;
  --taste-primary-disabled: #a8b8cc;
  --taste-body: #5b616e;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 64px / w400 / lh 1.0 / ls -1.6px
- **display-lg:** `Inter Tight` — 52px / w400 / lh 1.0 / ls -1.3px
- **button:** `Inter` — 16px / w600 / lh 1.15
- **caption:** `Inter` — 13px / w400 / lh 1.5
- **display-mega:** `Inter Tight` — 80px / w400 / lh 1.0 / ls -2px
- **display-md:** `Inter Tight` — 44px / w400 / lh 1.09 / ls -1px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `12px`, lg: `16px`, xl: `24px`.
- **Layered product-UI cards inside dark heroes** is the most distinctive decorative pattern — a `{component.product-ui-card-dark}` floats above a darker base canvas, often with a second...
- **Geometric brand illustrations** carry illustrative depth where shadows would otherwise.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.base}` 16px · `{spacing.md}` 20px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}`...
- **Section padding:** `{spacing.section}` (96px) for every major editorial band.

## Do & Avoid
- Reserve `{colors.primary}` (accent Blue) for primary CTAs, wordmark, brand-glyph illustrations, inline accent links.
- Set every CTA as `{rounded.pill}` (100px); every asset glyph as `{rounded.full}`.
- Keep Inter headlines at weight 400.
- Use the dark/light band rotation as page rhythm.
- Render every numerical value in JetBrains Mono via `{typography.number-display}`.
