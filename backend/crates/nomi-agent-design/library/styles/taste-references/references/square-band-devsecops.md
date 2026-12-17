# Taste Card: Square Band DevSecOps
- **Category:** Developer Tools & IDEs | **Archetype:** bento-product | **Mode:** light | **Fonts:** Plus Jakarta Sans
- **Best For:** DevSecOps platforms, enterprise engineering suites, crisp banded marketing

An analysis of this design language — this system-cornered, near-black and off-white enterprise system that alternates graphite bands with paper-white pricing grids, sets everything in Plus Jakarta Sans with a monospaced Mono voice for eyebrows and stats,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fcfbfc;
  --taste-surface: #f2f1f5;
  --taste-ink: #7759c2;
  --taste-ink-muted: #74717a;
  --taste-line: #d1d0d3;
  --taste-accent: #18171d;
  --taste-accent-ink: #fcfbfc;
  --taste-brand-orange: #fc6d26;
  --taste-brand-pink: #e53c97;
  --taste-tab-violet: #7225ba;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 16px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Plus Jakarta Sans` — 96px / w660 / lh 99.84px / ls -2.88px
- **heading-1:** `Plus Jakarta Sans` — 64px / w660 / lh 68px / ls -1.92px
- **heading-2:** `Plus Jakarta Sans` — 40px / w660 / lh 42px / ls -0.8px
- **body:** `Plus Jakarta Sans` — 16px / w400 / lh 24px
- **button:** `Plus Jakarta Sans` — 18px / w660 / lh 22.5px
- **heading-3:** `Plus Jakarta Sans` — 32px / w580 / lh 36px / ls -0.64px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `16px`, full: `9999px`.
- `{colors.primary}` fill with a matching 1px border, `{colors.on-primary}` label in `{typography.button}`, `{rounded.xs}`, padding 11px 16px, 47px tall, no shadow.
- `{colors.canvas}` fill with a 1px canvas border, `{colors.ink}` label in `{typography.button}`, `{rounded.xs}`, padding 11px 16px, 47px tall.

## Do & Avoid
- Keep every call to action ink or paper: `button-primary` on light bands, `button-primary-inverse` on graphite.
- Pair a filled button with `button-tertiary`, a bare label and chevron, never with a second filled button.
- Draw card groups with 1px `{colors.hairline}` on light and `{colors.hairline-dark}` on dark, at `{rounded.none}`.
- Reserve `{rounded.xs}` for buttons and fields and `{rounded.full}` for `badge-pill` and `badge-promo`.
- Render the brand gradient as dither, gradient text or a translucent fill, as on `button-hero-gradient`.
