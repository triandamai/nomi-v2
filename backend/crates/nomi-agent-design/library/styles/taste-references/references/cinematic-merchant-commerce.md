# Taste Card: Cinematic Merchant Commerce
- **Category:** Retail & Hospitality | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter Tight, Inter
- **Best For:** e-commerce platforms, merchant storefronts, cinematic dark heroes with crisp white/green CTAs

An inspired interpretation of Shopifi's design language — a cinematic commerce platform that runs two parallel design tracks. The marketing-hero and product-narrative pages live on near-black canvases with full-bleed photography of merchants, giant Inter...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #000000;
  --taste-surface: #0a0a0a;
  --taste-ink: #000000;
  --taste-line: #e4e4e7;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-canvas-cream: #fbfbf5;
  --taste-surface-elevated-dark: #1e2c31;
  --taste-shade-30: #d4d4d8;
  --taste-shade-40: #a1a1aa;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 70px / w330 / lh 1.0
- **display-lg:** `Inter Tight` — 55px / w330 / lh 1.16
- **caption:** `Inter` — 14px / w500 / lh 1.49 / ls 0.28px
- **display-xxl:** `Inter Tight` — 96px / w330 / lh 1.0 / ls 2.4px
- **display-md:** `Inter Tight` — 48px / w330 / lh 1.14
- **heading-xl:** `Inter Tight` — 28px / w500 / lh 1.28 / ls 0.42px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `5px`, md: `8px`, lg: `12px`, xl: `20px`, pill: `9999px`.
- **Base unit**: 8px (with denser sub-units 1, 2, 3, 4 for fine work).
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.huge}` 64px.
- Background `{colors.primary}` (black), text `{colors.on-primary}`, type `{typography.body-md}`, padding `{spacing.md} {spacing.xl}` (12px 24px), rounded `{rounded.pill}` 9999px.
- Pressed state `button-primary-pill-pressed`: background lifts to `{colors.shade-70}`.

## Do & Avoid
- Reserve `{colors.aloe-10}` and `{colors.pistachio-10}` for the light track only — they don't appear on cinematic black pages.
- Always use `{rounded.pill}` for buttons; never `{rounded.md}` or `{rounded.lg}`.
- Render display tiers at weight 330; bumping to 400 or 500 breaks the brand's thin-display signature.
- Use full-bleed photography on cinematic pages — let it escape the container.
- Apply `font-feature-settings: "ss03"` globally; the stylistic set is the brand's typographic signature.
