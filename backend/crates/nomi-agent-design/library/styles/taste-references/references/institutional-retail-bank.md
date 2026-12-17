# Taste Card: Institutional Retail Bank
- **Category:** Fintech & Commerce | **Archetype:** bento-product | **Mode:** light | **Fonts:** Open Sans
- **Best For:** consumer banking apps, checking/loan portals, trusted saturated blue and green actions

An inspired interpretation of this design language — a high-trust consumer-banking system built on a single saturated accent Blue, a deliberately separate "open an account" green, and Open Sans handling everything from 9 px legal disclosure to 42 px hero...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #ffffff;
  --taste-surface-2: #71b8ff;
  --taste-ink: #101820;
  --taste-ink-muted: #31373d;
  --taste-line: #bcbcbc;
  --taste-accent: #0060f0;
  --taste-accent-ink: #ffffff;
  --taste-success: #128842;
  --taste-warning: #d56b01;
  --taste-danger: #bf2155;
  --taste-sans: 'Open Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Open Sans` — 42px / w200 / lh 1.5
- **display-lg:** `Open Sans` — 32px / w700 / lh 0.8
- **heading-1:** `Open Sans` — 28px / w200 / lh 1.2
- **heading-2:** `Open Sans` — 28px / w600 / lh 1.29
- **body:** `Open Sans` — 16px / w400 / lh 1.5
- **button:** `Open Sans` — 16px / w600 / lh 1.15 / ls 0.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `5px`, md: `6px`, lg: `8px`, full: `9999px`.
- **Base unit**: 8 px (with sub-8 px fractional values for tight component padding).
- **Tokens (front matter)**: `{spacing.xxs}` 4 px · `{spacing.xs}` 6 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 24 px · `{spacing.xxl}` 32 px ·...
- Surface `{colors.canvas}`, text `{colors.ink}`, type `{typography.body-sm}`, bottom-border `{colors.hairline}`, padding `{spacing.md} {spacing.xl}`, height ~56 px.
- Inactive: text `{colors.ink}`, no underline.

## Do & Avoid
- Reserve `{colors.primary}` for navigation, sign-in, outlined CTAs, persona-tab indicators, link text, and full-bleed hero bands. Use it as the visual anchor on every page.
- Reserve `{colors.open-green}` exclusively for "Open now" / account-opening CTAs. The visual separation between blue and green is intentional and load-bearing.
- Use Open Sans for every typographic role. Lean on weight (200 / 400 / 600 / 700) to express hierarchy, not on switching families.
- Use `{rounded.md}` (6 px) for product cards and `{rounded.xs}` (4 px) for buttons — keep the radius vocabulary modest.
- Reach for a full-bleed `{colors.primary}` band whenever a page needs emphasis — it's the brand's signature rhythm device.
