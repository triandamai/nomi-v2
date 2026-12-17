# Taste Card: Cyan Stage Web Cloud
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** web hosting platforms, rounded white showcase stages, crisp cyan action pills

An analysis of this design language — a warm off-white canvas of large rounded white stages, near-black Inter headlines set tight, one electric-cyan pill for every primary action, this system Plex Mono for small uppercase labels, and a...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f7f6f4;
  --taste-surface: #ffffff;
  --taste-ink: #131619;
  --taste-ink-muted: #f0eeea;
  --taste-line: #e7e5e0;
  --taste-accent: #01d4e5;
  --taste-accent-ink: #131619;
  --taste-tone-1: #56534c;
  --taste-ink-subtle: #736f67;
  --taste-accent-teal: #10ddc4;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 20px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 80px / w600 / lh 1 / ls -3.2px
- **card-title:** `Inter` — 26px / w500 / lh 1.2
- **body:** `Inter` — 16px / w400 / lh 1.5
- **button:** `Inter` — 15px / w500 / lh 1
- **caption:** `Inter` — 12px / w400 / lh 1.5
- **heading-xl:** `Inter` — 60px / w600 / lh 1 / ls -2.4px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `6px`, sm: `12px`, md: `20px`, lg: `30px`, xl: `37px`.
- `{colors.primary}` fill with a matching 2px border, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 10px 17px, 39px tall. Stretches to card width on pricing.
- `{colors.primary}` fill and 2px border, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 0px 17px, 40px tall, with a small up-right arrow after the label.

## Do & Avoid
- Use `button-primary` in `{colors.primary}` for the single main action of each block, with the `{colors.on-primary}` label.
- Pair a primary pill with `button-outline` on white or canvas and with `button-soft` on product pages.
- Put content on white `product-stage` or `workflow-card` surfaces at `{rounded.lg}` over `{colors.canvas}`.
- Set headlines in `{typography.display}` or `{typography.heading-xl}` with their negative tracking.
- Use `{typography.mono-label}` uppercase for units, counters and footer headings, as in `stat-card`.
