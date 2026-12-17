# Taste Card: Sky Blue Data Cloud
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** Plus Jakarta Sans, Lato
- **Best For:** enterprise data warehouses, B2B cloud platforms, white/cool-grey with sky-blue CTA

An analysis of this design language — a bright enterprise site on white and cool-grey bands, where one sky blue carries every primary action, highlighted headline line and link, heavy Plus Jakarta Sans display type shouts in two-tone black and blue, pill...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #fbfbfb;
  --taste-ink: #000000;
  --taste-ink-muted: #666666;
  --taste-line: #cccccc;
  --taste-accent: #249edc;
  --taste-accent-ink: #ffffff;
  --taste-primary-deep: #11567f;
  --taste-surface-soft: #f6f9fa;
  --taste-surface-card: #fafafa;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Plus Jakarta Sans` — 64px / w900 / lh 0.84
- **body:** `Lato` — 16px / w400 / lh 24px
- **button:** `Plus Jakarta Sans` — 16px / w800 / lh 20px
- **caption:** `Lato` — 12px / w400 / lh 16px
- **display-hero:** `Plus Jakarta Sans` — 80px / w900 / lh 0.8 / ls -0.887px
- **price-display:** `Plus Jakarta Sans` — 64px / w900 / lh 1.2

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `8px`, lg: `12px`, xl: `16px`.
- `{colors.primary}` fill with a matching 1px border, `{colors.on-primary}` uppercase label in `{typography.button}`, `{rounded.pill}`, padding 16px 32px, 54px tall.
- `{colors.canvas}` fill, 1px `{colors.primary}` border, `{colors.primary}` label in `{typography.button}`, `{rounded.pill}`, padding 16px 32px, 54px tall.

## Do & Avoid
- Split headlines into a `{colors.ink}` first line and a `{colors.primary}` second line in `{typography.display}`.
- Use `button-primary` for the main action and `button-outline` for the alternative; keep both uppercase in `{typography.button}` at `{rounded.pill}`.
- Switch to `button-black` or `button-on-blue` whenever a pill sits on a `{colors.primary}` surface.
- Put an uppercase `{typography.eyebrow}` label in `{colors.ink-muted}` above every section heading.
- Lift cards with the level 1 shadow or a `{colors.hairline-soft}` outline, never both heavy.
