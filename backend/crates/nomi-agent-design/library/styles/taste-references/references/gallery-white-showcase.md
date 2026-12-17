# Taste Card: Gallery White Showcase
- **Category:** Design & Creative | **Archetype:** bento-product | **Mode:** light | **Fonts:** Plus Jakarta Sans
- **Best For:** creative marketplaces, portfolio directories, image-first white grid with black pills

An analysis of this design language — a white, gallery-first marketplace set in Plus Jakarta Sans, where near-black ink pills carry every action, a single pink marks search and highlighted words, lilac-tinted greys run the filters and badges, and an...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f3f3f6;
  --taste-surface-2: #fcf3fb;
  --taste-ink: #fdedf3;
  --taste-ink-muted: #ecebf0;
  --taste-line: #e7e7e9;
  --taste-accent: #0d0c22;
  --taste-accent-ink: #ffffff;
  --taste-tone-1: #ea4c89;
  --taste-surface-tab: #faf9fb;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Plus Jakarta Sans` — 52px / w600 / lh 62.4px
- **body:** `Plus Jakarta Sans` — 16px / w400 / lh 21px
- **button:** `Plus Jakarta Sans` — 14px / w700 / lh 14px
- **display-story:** `Plus Jakarta Sans` — 62px / w600 / lh 62px / ls 0.62px
- **stat:** `Plus Jakarta Sans` — 64px / w600 / lh 113px
- **heading-story:** `Plus Jakarta Sans` — 48px / w600 / lh 57.6px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `12px`, lg: `16px`, xl: `24px`.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 40px · `{spacing.section}`...
- Pills pad 12 to 24px, story cards 26 to 42px; chips sit 8px apart.
- `{colors.primary}` fill with a 1px matching border, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 0 24px, 49px tall. Label "Start Your Project Brief".
- `{colors.primary}`, `{colors.on-primary}` text in `{typography.button-nav}`, `{rounded.full}`, padding 0 24px, 48px tall.

## Do & Avoid
- Use `{colors.primary}` ink pills for the main action on every page.
- Keep `{colors.accent}` pink for search submit, one highlighted word and the careers pill.
- Let thumbnails carry the color; keep chrome in white, ink and lilac greys.
- Show a `{colors.surface-muted}` placeholder in every thumbnail frame before the image loads.
- Keep metadata on one line under a shot: avatar, name, badge, counts.
