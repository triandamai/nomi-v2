# Taste Card: Warm Paper Wiki Blocks
- **Category:** Productivity & SaaS | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** all-in-one workspaces, note/wiki apps, calm monochrome warmth with serif headings

This system presents itself as the all-in-one workspace through a confident, illustration-rich brand voice — anchored by a deep navy hero band ({colors.brand-navy}) decorated with brand-colored sticky-note dots and mesh wire illustrations, a signature...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f8f5e8;
  --taste-surface: #ffe8d4;
  --taste-surface-2: #fde0ec;
  --taste-ink: #0075de;
  --taste-ink-muted: #5d5b54;
  --taste-line: #e5e3df;
  --taste-accent: #5645d4;
  --taste-accent-ink: #ffffff;
  --taste-success: #1aae39;
  --taste-warning: #dd5b00;
  --taste-danger: #e03131;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter` — 56px / w600 / lh 1.10 / ls -1px
- **heading-1:** `Inter` — 48px / w600 / lh 1.15 / ls -0.5px
- **heading-2:** `Inter` — 36px / w600 / lh 1.20 / ls -0.5px
- **caption:** `Inter` — 13px / w400 / lh 1.40
- **hero-display:** `Inter` — 80px / w600 / lh 1.05 / ls -2px
- **heading-3:** `Inter` — 28px / w600 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `20px`.
- Hero workspace mockup card uses deep diffuse drop shadow (Level 3) — significant elevation against the navy band
- Pastel feature cards carry their own visual weight via tint backgrounds
- **Base unit**: 4px (8px primary increment)
- **Tokens**: `{spacing.xxs}` (4px) through `{spacing.hero}` (120px)

## Do & Avoid
- Use `{colors.primary}` (purple) as the dominant CTA across all surfaces — it's the brand's recognizable signal
- Pair deep navy hero bands ({colors.brand-navy}) with the purple button + decorative sticky-note dots
- Use pastel feature card tints (peach, rose, mint, lavender, sky, yellow) generously
- Use `{colors.card-tint-yellow-bold}` for high-emphasis "Ask the assistant"-style banner cards
- Apply `{rounded.md}` (8px) to buttons consistently — this system uses rectangles, not pills
