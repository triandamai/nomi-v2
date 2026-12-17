# Taste Card: Cool Grey Pipeline CI
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter, Space Grotesk
- **Best For:** CI/CD pipelines, DevOps status dashboards, cool-grey and deep-navy enterprise bands

An analysis of this design language — a cool-grey developer-platform system that alternates pale #f4f6f9 bands with deep navy panels, sets light-weight Inter headlines against oversized Space Grotesk wordmarks, and reserves its signature mint-green pill...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f4f6f9;
  --taste-surface: #ffffff;
  --taste-ink: #161616;
  --taste-ink-muted: #2e3c52;
  --taste-line: #d7dbe3;
  --taste-accent: #00db75;
  --taste-accent-ink: #005700;
  --taste-primary-edge: #48a35a;
  --taste-primary-glow: #00f583;
  --taste-arrow-green: #00b35f;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 16px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 71px / w500 / lh 1.2
- **body:** `Inter` — 16px / w400 / lh 1.5
- **button:** `Inter` — 18px / w500 / lh 1.6
- **caption:** `Inter` — 14px / w400 / lh 1.6
- **wordmark:** `Space Grotesk` — 170px / w700 / lh 1.12
- **stat:** `Space Grotesk` — 57px / w500 / lh 1.3

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `6px`, sm: `8px`, lg: `16px`, full: `9999px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button-sm}`, `{rounded.full}`, padding 8px 16px, 38px tall, 1px `{colors.primary-edge}` border. Search and globe...
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}` followed by an arrow, `{rounded.full}`, padding 8px 24px, 47px tall, 1px `{colors.primary-edge}` border.

## Do & Avoid
- Use `{colors.primary}` with a `{colors.on-primary}` label for every primary CTA, always as a `{rounded.full}` pill with an arrow.
- Swap the button border to `{colors.primary-glow}` when the mint button sits on `{colors.navy}` or `{colors.slate}`.
- Pair the mint button with a slate secondary: `button-slate` on light, `button-slate-on-dark` in the hero card, `button-slate-light` in the wordmark band.
- Keep headlines in Inter weight 400 and let size carry hierarchy; reserve weight 500 for `{typography.display}` and buttons.
- Close each page with `band-wordmark-cta`: lowercase `{typography.wordmark}` cropped at the edge.
