# Taste Card: Binary Hardware Retail
- **Category:** Retail & Hospitality | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** consumer tech storefronts, photography-first product pages, crisp light/dark surface split

This system design system spans hardware commerce (Quest VR, Ray-Ban this system AI glasses) and brand surfaces with a confident product-merchandising voice. The system pairs a stark white canvas with full-bleed photographic product cards, a confident...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #24e400;
  --taste-surface: #f1f4f7;
  --taste-ink: #000000;
  --taste-ink-muted: #4b4c4f;
  --taste-line: #ced0d4;
  --taste-accent: #0064e0;
  --taste-accent-ink: #ffffff;
  --taste-success: #31a24c;
  --taste-warning: #f7b928;
  --taste-primary-deep: #0457cb;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 100px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter` — 48px / w500 / lh 1.17
- **caption:** `Inter` — 12px / w400 / lh 1.33
- **hero-display:** `Inter` — 64px / w500 / lh 1.16
- **heading-lg:** `Inter` — 36px / w500 / lh 1.28
- **heading-md:** `Inter` — 28px / w300 / lh 1.21
- **heading-sm:** `Inter` — 24px / w500 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `2px`, sm: `4px`, md: `6px`, lg: `8px`, xl: `16px`, xxl: `24px`.
- Photography-as-depth: full-bleed product imagery on `{rounded.xxxl}` cards creates atmospheric layering without shadows.
- Translucent overlays (`rgba(255, 255, 255, 0.1)` to `rgba(10, 19, 23, 0.12)`) cover dark hero photography to lift legibility of overlaid text.
- **Base unit**: 4px increment with 8px as the dominant primary step.
- **Tokens**: `{spacing.xxs}` (4px) · `{spacing.xs}` (8px) · `{spacing.sm}` (10px) · `{spacing.md}` (12px) · `{spacing.base}` (16px) · `{spacing.lg}` (20px) · `{spacing.xl}` (24px) ·...

## Do & Avoid
- Reserve `{colors.primary}` (cobalt) for buy-now CTAs only — its visual weight is meaningful precisely because it doesn't appear on marketing pages.
- Use `{colors.ink-button}` (black) for marketing-surface primary CTAs. Pair with `{colors.button-secondary}` this system outline for the secondary action.
- Apply `{rounded.full}` to every button, every category pill, every badge, every chip — buttons are NEVER squared in this system system.
- Apply `{rounded.xxxl}` to photographic product cards and `{rounded.xl}` to icon-feature tiles to maintain the visible card-hierarchy contrast.
- Switch on `ss01, ss02` this system for any Optimistic VF heading. Never one stylistic set without the other.
