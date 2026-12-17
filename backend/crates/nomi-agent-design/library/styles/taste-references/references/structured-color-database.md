# Taste Card: Structured Color Database
- **Category:** Design & Creative | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** spreadsheet-database apps, operations builders, structured tables with lively category tags

A sober, editorial workflow-software interface anchored on white canvas and dark-ink type, where brand voltage comes from full-bleed signature cards in coral, dark green, peach, and dark navy that punctuate long-scroll explainer pages. Primary actions use...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f8fafc;
  --taste-ink: #181d26;
  --taste-ink-muted: #41454d;
  --taste-line: #dddddd;
  --taste-accent: #181d26;
  --taste-accent-ink: #ffffff;
  --taste-success: #006400;
  --taste-primary-active: #0d1218;
  --taste-body: #333840;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 10px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 48px / w500 / lh 1.1
- **display-lg:** `Inter` — 40px / w400 / lh 1.2
- **button:** `Inter` — 16px / w500 / lh 1.4
- **caption:** `Inter` — 14px / w500 / lh 1.35 / ls 0.16px
- **display-md:** `Inter` — 32px / w400 / lh 1.2
- **title-lg:** `Inter` — 24px / w400 / lh 1.35 / ls 0.12px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `2px`, sm: `6px`, md: `10px`, lg: `12px`, pill: `9999px`, full: `9999px`.
- **Vertical rainbow stripes** appear on the articles hero only — multi-color vertical bands sitting on `{colors.surface-dark-elevated}`. This is a single-page treatment, not a system-wide...
- **Photography-as-depth** in the demo-card grid: every card carries a real product UI screenshot or mockup, contributing depth through legible artifact density rather than decorative effects.
- **Base unit:** 4px (all spacing snaps to 4-multiples).
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...

## Do & Avoid
- Keep `{component.button-primary}` near-black. The brand's primary CTA is `{colors.primary}`, not the link blue. Mixing them up turns a confident hero into a confused one.
- Reserve `{component.button-primary}` for one primary action per viewport. The system is designed for scarcity at the brand-action layer.
- Use `{component.button-secondary}` (white with hairline outline) as the natural pair with `{component.button-primary}`. The two this system form this system signature button row.
- Trust whitespace as the hero atmosphere. Hero bands are intentionally calm — no gradient, no mesh, no atmospheric backdrop. Going against this reads as off-brand.
- Use `{component.signature-coral-card}`, `{component.signature-forest-card}`, and `{component.hero-card-dark}` to break editorial monotony. These are the brand's voltage moments.
