# Taste Card: Warm Stone Lakehouse
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** DM Sans
- **Best For:** enterprise data platforms, B2B analytics suites, warm stone and deep navy-teal bands

An analysis of this design language — an enterprise data platform site that alternates white and warm-stone bands with deep navy-teal sections, sets everything in DM Sans with DM Mono eyebrows and figures, and keeps every action this system: a hot red fill...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f9f7f4;
  --taste-ink: #016bc1;
  --taste-ink-muted: #5a6f77;
  --taste-line: #dce0e2;
  --taste-accent: #eb1600;
  --taste-accent-ink: #ffffff;
  --taste-success: #00875c;
  --taste-brand-red: #ff3621;
  --taste-coral: #ff5f46;
  --taste-sans: 'DM Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `DM Sans` — 80px / w500 / lh 96px
- **display:** `DM Sans` — 56px / w500 / lh 68px
- **display-lg:** `DM Sans` — 64px / w500 / lh 72px
- **card-title:** `DM Sans` — 28px / w500 / lh 36px
- **body:** `DM Sans` — 16px / w400 / lh 24px
- **button:** `DM Sans` — 16px / w500 / lh 24px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, md: `8px`, badge: `11px`, pill: `20px`, full: `9999px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, this system corners, padding 8px 24px, 40px tall, no border or shadow.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, this system corners, padding 12px, 40px tall, after the "Login" and "Contact Us" text links.

## Do & Avoid
- Use `button-primary` for the one main action per section, paired with `button-dark` for the alternative.
- Keep buttons, inputs and cards at `{rounded.none}`; save `{rounded.pill}` for `tab-pill` and `{rounded.full}` for carousel arrows.
- Put DM Mono eyebrows above section titles: `{colors.coral-soft}` on navy, `{colors.eyebrow-red}` on light.
- Alternate `{colors.canvas}`, `{colors.surface-warm}` and `{colors.navy-deep}` bands so sections separate without borders.
- Write text links in `{colors.link}` with a trailing arrow.
