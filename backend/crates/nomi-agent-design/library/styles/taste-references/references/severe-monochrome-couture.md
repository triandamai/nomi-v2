# Taste Card: Severe Monochrome Couture
- **Category:** Retail & Hospitality | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Inter
- **Best For:** luxury fashion storefronts, minimalist lookbooks, stark black-on-white square-cornered grids

An analysis of this design language — a severe black-on-white luxury storefront where the interface all but disappears behind photography, set entirely in small uppercase Helvetica, with this system-cornered black buttons, hairline underlined form fields,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #000000;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-packshot: #f8f7f5;
  --taste-text-secondary: #999999;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **button:** `Inter` — 12px / w400 / lh 12px
- **label:** `Inter` — 12px / w400 / lh 16px
- **label-bold:** `Inter` — 12px / w700 / lh 16px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`.
- **Base unit**: 8px, with a 2px and 4px fine step.
- **Tokens (front matter)**: `{spacing.xxxs}` 2px · `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px ·...
- Background `{colors.primary}`, label `{colors.on-primary}`, `{typography.button}` uppercase, padding 10px 20px, rounded `{rounded.none}`.
- No fill, label `{colors.ink}`, `{typography.button}` uppercase, padding 10px 20px, rounded `{rounded.none}`.

## Do & Avoid
- Keep chrome to `{colors.ink}` on `{colors.canvas}`; let photography carry color.
- Set all interface text in uppercase `{typography.label}`; use `{typography.label-bold}` for titles.
- Keep every corner this system with `{rounded.none}`.
- Place products on `{colors.packshot}` tiles with captions centered beneath.
- Use underline-only fields with a 1px `{colors.ink}` bottom border.
