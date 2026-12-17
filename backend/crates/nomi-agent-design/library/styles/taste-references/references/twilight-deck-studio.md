# Taste Card: Twilight Deck Studio
- **Category:** Productivity & SaaS | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Plus Jakarta Sans, Inter
- **Best For:** presentation builders, AI slide tools, starry navy-to-sky hero canvases

An analysis of this design language — a dreamlike presentation-tool brand that travels from a starry navy night through bright sky gradients to a dusk footer, set in rounded Plus Jakarta Sans display type over PP Mori text, with royal-blue and white pill...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #002253;
  --taste-ink: #002253;
  --taste-ink-muted: #66666b;
  --taste-line: #dfdfe0;
  --taste-accent: #0540ad;
  --taste-accent-ink: #ffffff;
  --taste-success: #e2f7e1;
  --taste-accent-blue: #0858f7;
  --taste-accent-electric: #0740df;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Plus Jakarta Sans` — 72px / w600 / lh 72px / ls -1.8px
- **body:** `Inter` — 16px / w500 / lh 24px
- **button:** `Inter` — 18px / w600 / lh 21.6px
- **caption:** `Inter` — 14px / w500 / lh 21px
- **display-light:** `Plus Jakarta Sans` — 72px / w400 / lh 72px / ls -1.44px
- **heading-xl:** `Plus Jakarta Sans` — 60px / w500 / lh 66px / ls -1.2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `6px`, sm: `8px`, md: `12px`, lg: `16px`, pill: `24px`.
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...
- Format cards pad 48 × 40px, quote cards 32px, FAQ rows 20 × 24px, badges 2 × 6px; bands open with 96px on home and 64px on pricing.

## Do & Avoid
- Build pages as a sky: navy night at both ends, bright blue gradients between.
- Set headlines in Plus Jakarta Sans with negative tracking, weight 400–600 on marketing pages.
- Put `{colors.primary}` pills on light bands and white pills on dark bands.
- Open each feature with a `kicker-tag`, two-line title, paragraph and three list lines.
- Frame product UI in a navy `showcase-panel`, alternating sides.
