# Taste Card: Saturated Blue Git
- **Category:** Developer Tools & IDEs | **Archetype:** bento-product | **Mode:** light | **Fonts:** Plus Jakarta Sans, Inter
- **Best For:** team git platforms, enterprise collaboration suites, structured blue marketing

An analysis of this design language — this system code-hosting product told on a bright white canvas in one saturated blue, with soft-geometric Plus Jakarta Sans headlines, pill-shaped CTAs, angled color bands that tilt the page rhythm, and...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #e9f2fe;
  --taste-ink: #101214;
  --taste-ink-muted: #505258;
  --taste-line: #b7b9be;
  --taste-accent: #1868db;
  --taste-accent-ink: #ffffff;
  --taste-success: #5b7f24;
  --taste-primary-deep: #0052cc;
  --taste-icon-blue: #1558bc;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Plus Jakarta Sans` — 64px / w500 / lh 1.04 / ls -1.28px
- **body:** `Inter` — 16px / w400 / lh 1.56 / ls -0.16px
- **button:** `Inter` — 16px / w500 / lh 20px
- **display-heavy:** `Plus Jakarta Sans` — 48px / w800 / lh 56px
- **heading-xl:** `Plus Jakarta Sans` — 40px / w500 / lh 48px / ls -0.4px
- **heading-xl-bold:** `Plus Jakarta Sans` — 40px / w700 / lh 48px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `3px`, sm: `4px`, md: `8px`, lg: `20px`, xl: `24px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 8px 22px, 40px tall, 2px border in the fill color.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button-lg}`, `{rounded.full}`, padding 10px 22px, 48px tall; the largest pill on the site.

## Do & Avoid
- Keep `{colors.primary}` as the only saturated interface color; let it fill `button-primary-nav`, `button-primary-hero` and the blue bands.
- Use `{rounded.full}` pills for every marketing button and `{rounded.lg}` for every bordered card.
- Pair a primary pill with a `link-arrow`, never with a second filled button.
- Cut one edge of `band-blue-angled`, `band-lime` and `band-dark-angled` on a diagonal to break the stack of rectangles.
- Show the real product inside `screenshot-slab-frame` instead of abstract hero art.
