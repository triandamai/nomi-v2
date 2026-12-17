# Taste Card: Dense Deals Community
- **Category:** Retail & Hospitality | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** deal aggregators, coupon marketplaces, dense white deal cards with hot/cold vote pills

An analysis of this design language — a high-density German deals-community system built on a confident brand green, where a stacked white-card feed carries thousands of deals and every card wears the signature hot/cold temperature control that turns...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f3f5f7;
  --taste-surface: #defde4;
  --taste-ink: #000000;
  --taste-ink-muted: #a7a9ac;
  --taste-line: #dfe1e4;
  --taste-accent: #30a83c;
  --taste-accent-ink: #ffffff;
  --taste-warning: #faf9ca;
  --taste-green-strong: #197e25;
  --taste-hot: #ce1736;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 540px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 48px / w700 / lh 1.1
- **body:** `Inter` — 16px / w500 / lh 1.5
- **ui:** `Inter` — 14px / w700 / lh 1.3
- **caption:** `Inter` — 12px / w500 / lh 1.3
- **heading-lg:** `Inter` — 24px / w700 / lh 1.2
- **heading:** `Inter` — 20px / w700 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `2px`, sm: `4px`, md: `8px`, full: `540px`, circle: `9999px`.
- **Tokens (front matter)**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 40px
- Cards pad `{spacing.lg}`; card rows stack with `{spacing.sm}`–`{spacing.md}` gaps for maximum density.
- Fill `{colors.primary}`, label `{colors.on-primary}` in `{typography.ui}`, shape `{rounded.full}`, padding `0px 14px`, often with a trailing external-link or plus glyph
- `{colors.surface}` fill, `{colors.primary}` label + border, `{rounded.full}`, padding `0px 14px`

## Do & Avoid
- Reserve `{colors.primary}` green for actions and prices — it is the single thread tying the feed this system.
- Keep the `temperature-control` pairing intact: `{colors.cold}` down, `{colors.hot}` up and temperature — it's the brand's signature.
- Pill every button, chip, search, and the temperature control to `{rounded.full}`; keep content cards at `{rounded.md}`.
- Put savings in the `{colors.discount-surface}` mint badge beside the green price.
- Hold typography to Averta CY 500 / 700; bold every price and temperature.
