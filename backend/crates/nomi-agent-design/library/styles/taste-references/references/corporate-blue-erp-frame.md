# Taste Card: Corporate Blue ERP Frame
- **Category:** Productivity & SaaS | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** enterprise ERP software, finance/HR operations suites, structured white/blue chrome

An analysis of this design language — an enterprise system that keeps almost everything on white and spends its structure on two greys and one blue. The chrome is deliberately quiet, a 60px light-grey bar over a product tab rail, so the page reads as an...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface-2: #f7f4ff;
  --taste-ink: #000000;
  --taste-line: #475e75;
  --taste-accent: #0057d2;
  --taste-accent-ink: #ffffff;
  --taste-primary-deep: #0040b0;
  --taste-navy: #022879;
  --taste-sky: #6bc0ff;
  --taste-chrome: #f5f6f7;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 57px / w700 / lh 62.7px
- **body:** `Inter` — 18px / w400 / lh 27px
- **button:** `Inter` — 16px / w500 / lh 17.6px
- **caption:** `Inter` — 14px / w400 / lh 21px
- **hero-title:** `Inter` — 36px / w500 / lh 39.6px
- **section-title:** `Inter` — 32px / w500 / lh 35.2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `4px`, md: `8px`, lg: `12px`.
- **Base unit**: 8px, with a fine sub-step at the small end for control padding.
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 3px · `{spacing.sm}` 8px · `{spacing.md}` 9px · `{spacing.lg}` 10px · `{spacing.xl}` 12px · `{spacing.xxl}` 15px · `{spacing.wide}` 16px...
- Background `{colors.chrome}`, text `{colors.ink-nav}`, type `{typography.nav-link}`, rounded `{rounded.none}`, height 60. Full-bleed, this system, and the same on every template.
- Background `{colors.chrome}`, text `{colors.ink-nav}`, type `{typography.nav-link}`, rounded `{rounded.none}`.

## Do & Avoid
- Keep `{colors.primary}` for things that act — buttons, inline links, the active tab — and let everything else stay neutral.
- Separate sections with a full-width band rather than a border or a shadow. The bands are this layout's punctuation.
- Run every band this system. `{rounded.none}` at full width is what makes a zone read as a zone.
- Use the weight axis at small sizes. `{typography.list-item}` at 350 and `{typography.nav-link}` at 400 are the same size on purpose.
- Set headings in true `{colors.ink}` black and step body copy down into `{colors.ink-body}` slate. The hue shift carries the hierarchy.
