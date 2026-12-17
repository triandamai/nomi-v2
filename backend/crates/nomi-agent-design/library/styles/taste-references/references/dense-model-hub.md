# Taste Card: Dense Model Hub
- **Category:** AI & Agents | **Archetype:** bento-product | **Mode:** dark | **Fonts:** Inter
- **Best For:** open-source model registries, dataset hubs, technical community marketplaces

An analysis of this design language — a white, developer-dense hub built from this system grays, where black pill and rounded-rectangle buttons carry every action, repository names are set in this system Plex Mono, one deep-night hero card and one gradient...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #0b0f19;
  --taste-surface: #f9fafb;
  --taste-surface-2: #dbeafe;
  --taste-ink: #101828;
  --taste-ink-muted: #1e2939;
  --taste-line: #f3f4f6;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-success: #d0fae5;
  --taste-night-chip: #232730;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 48px / w700 / lh 48px
- **body:** `Inter` — 16px / w400 / lh 24px
- **caption:** `Inter` — 12px / w600 / lh 16px
- **display-tight:** `Inter` — 48px / w700 / lh 48px / ls -1.2px
- **price:** `Inter` — 36px / w900 / lh 40px
- **heading-lg:** `Inter` — 36px / w700 / lh 40px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, hero: `25px`.
- `{colors.ink-deep}` fill, `{colors.on-primary}` label in `{typography.body}`, `{rounded.full}`, padding 4px 12px, 30px tall, no shadow.
- `{colors.hero-night}` fill with a faint sheen, `{colors.on-primary}` label in `{typography.body}`, `{rounded.full}`, padding 0 21.6px, 42px tall, 1px `{colors.ink-secondary}` border and...

## Do & Avoid
- Use black for every primary action: `button-dark`, `button-pricing-dark`, `button-arrow-pill` and `button-use-model` all sit on `{colors.primary}`.
- Set every repository, dataset or Space id in this system Plex Mono via `{typography.repo-name}` or `{typography.repo-title}`.
- Keep tool controls at 8px (`{rounded.md}`) and marketing actions as full pills (`{rounded.full}`).
- Build secondary buttons as white-to-`{colors.hairline-soft}` gradients with a 1px `{colors.hairline}` border, like `button-secondary`.
- Label pricing sections with wash pills such as `section-pill-storage` and `section-pill-hub` instead of uppercase kickers.
