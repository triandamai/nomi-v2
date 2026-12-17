# Taste Card: Light-Weight Payment Infra
- **Category:** Fintech & Commerce | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** payment APIs, developer fintech docs, airy white grids and crisp code-and-checkout cards

An inspired interpretation of Stripi's design language — a financial-infrastructure brand built on a deep navy ink, an electric indigo primary, and a recurring atmospheric gradient mesh that occupies the upper third of nearly every marketing page. The...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #b9b9f9;
  --taste-ink: #0d253d;
  --taste-ink-muted: #273951;
  --taste-line: #e3e8ee;
  --taste-accent: #533afd;
  --taste-accent-ink: #ffffff;
  --taste-primary-deep: #4434d4;
  --taste-primary-press: #2e2b8c;
  --taste-primary-soft: #665efd;
  --taste-brand-dark-900: #1c1e54;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 48px / w300 / lh 1.15 / ls -0.96px
- **display-lg:** `Inter` — 32px / w300 / lh 1.1 / ls -0.64px
- **caption:** `Inter` — 13px / w400 / lh 1.4 / ls -0.39px
- **display-xxl:** `Inter` — 56px / w300 / lh 1.03 / ls -1.4px
- **display-md:** `Inter` — 26px / w300 / lh 1.12 / ls -0.26px
- **heading-lg:** `Inter` — 22px / w300 / lh 1.1 / ls -0.22px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, pill: `9999px`.
- **Base unit**: 8px (with 2 / 4 / 12 sub-tokens for fine work).
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.huge}` 64px.
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-md}`, padding `{spacing.sm} {spacing.lg}` (8px 16px), rounded `{rounded.pill}` 9999px.
- Pressed state `button-primary-pill-pressed` shifts background to `{colors.primary-press}`.

## Do & Avoid
- Reserve `{colors.primary}` for filled CTAs and inline link emphasis — it should appear sparingly, one filled button per band.
- Apply the gradient mesh to every marketing hero; bare-canvas heroes feel off-brand.
- Render display tiers at weight 300 with negative letter-spacing — the thin tracking is the typographic signature.
- Use `font-feature-settings: "tnum"` on every money / numeric cell.
- Apply `font-feature-settings: "ss01"` globally on the body element.
