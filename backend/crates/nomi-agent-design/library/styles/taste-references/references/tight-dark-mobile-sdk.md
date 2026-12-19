# Taste Card: Tight Dark Mobile SDK
- **Category:** Developer Tools & IDEs | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** mobile developer SDKs, cross-platform build dashboards, crisp dark tooling

A React Native developer-platform whose marketing site reads like a quietly-confident infrastructure brand. The base canvas is pure white with a soft sky-blue gradient atmospheric wash behind the hero; near-black ink (`#171717`) carries body and display...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #ffffff;
  --taste-ink: #0d74ce;
  --taste-ink-muted: #476cff;
  --taste-line: #f0f0f3;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-success: #16a34a;
  --taste-warning: #ab6400;
  --taste-danger: #eb8e90;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 48px / w600 / lh 1.1 / ls -1.44px
- **display-lg:** `Inter` — 36px / w600 / lh 1.15 / ls -1.08px
- **button:** `Inter` — 14px / w500 / lh 1.0
- **caption:** `Inter` — 13px / w400 / lh 1.4
- **display-mega:** `Inter` — 64px / w600 / lh 1.05 / ls -1.92px
- **display-md:** `Inter` — 28px / w600 / lh 1.2 / ls -0.84px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- **Sky-blue gradient backdrop** in the hero only — atmospheric depth without claiming to be a brand color.
- **Device mockup composite** as page chrome — laptop and phone frames showing real developer surfaces.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.base}` 16px · `{spacing.md}` 20px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}`...
- **Section padding:** 96px.

## Do & Avoid
- Reserve `{colors.primary}` (black) for primary CTAs.
- Use `{colors.text-link}` (blue) for inline body links only — never on CTAs or buttons.
- Set every CTA at `{rounded.md}` (8px) — developer dialect.
- Use Inter at weight 600 for display, 400 for body.
- Render every code surface in JetBrains Mono.
