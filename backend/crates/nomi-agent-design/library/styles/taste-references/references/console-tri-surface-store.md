# Taste Card: Console Tri-Surface Store
- **Category:** Media & Consumer | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** gaming storefronts, entertainment hubs, deep console dark bands and crisp cyan focus

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #d63d00;
  --taste-surface: #181818;
  --taste-ink: #0064b7;
  --taste-line: #f3f3f3;
  --taste-accent: #0070d1;
  --taste-accent-ink: #ffffff;
  --taste-warning: #c81b3a;
  --taste-primary-active: #004d8d;
  --taste-link-dark: #53b1ff;
  --taste-commerce: #d53b00;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 54px / w300 / lh 1.25 / ls -0.1px
- **display-lg:** `Inter` — 44px / w300 / lh 1.25 / ls 0.1px
- **display-md:** `Inter` — 35px / w300 / lh 1.25
- **heading-xl:** `Inter` — 28px / w300 / lh 1.25 / ls 0.1px
- **heading-lg:** `Inter` — 22px / w300 / lh 1.25 / ls 0.1px
- **heading-md:** `Inter` — 18px / w600 / lh 1

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `4px`, md: `8px`, lg: `16px`, full: `9999px`.
- **Console product photography** — DualSense controller and PS5 console renders shot on neutral white with crisp edge lighting, full-bleed inside the light-canvas band.
- **Game key art** — full-bleed cinematic stills (Marathon, the latest blockbuster releases) inside dark-canvas bands with title lockup overlaid in the lower-left.
- **Base unit:** 8px (with finer 4/12px steps for tight inline gaps).
- **Tokens (front matter):** `{spacing.xxs}` (4px) · `{spacing.xs}` (8px) · `{spacing.sm}` (12px) · `{spacing.md}` (16px) · `{spacing.lg}` (24px) · `{spacing.xl}` (32px) · `{spacing.xxl}`...

## Do & Avoid
- Reserve `{colors.primary}` (accent Blue) for primary CTAs and the footer surface only. The blue band is precious — at most one full-bleed blue band per page.
- Reserve `{colors.commerce}` (orange) for store/buy/pre-order CTAs only. It is never used on marketing chrome or hero pills.
- Use this system SST at weight 300 for display headings (54 / 44 / 35 / 28 / 22). The light weight is the brand voice.
- Stack content sections at `{spacing.section}` (96px) rhythm with the next band's surface color taking over the page edge-to-edge — no decorative dividers between bands.
- Use `{rounded.full}` (9999px) on every CTA pill and `{rounded.md}` (8px) on every product card. The two-radius vocabulary is the entire shape system aside from inputs.
