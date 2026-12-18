# Taste Card: Graph Paper Code Forge
- **Category:** Developer Tools & IDEs | **Archetype:** bento-product | **Mode:** hybrid | **Fonts:** Plus Jakarta Sans
- **Best For:** code hosting platforms, developer portals, graph-grid light/dark dual themes

An analysis of this design language — a graph-paper marketing site that frames every page in hairline grid columns, switches between a white light theme (home, pricing) and a pure-black dark theme (product and enterprise pages), sets display and body in...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f2f5f3;
  --taste-ink: #0055d5;
  --taste-ink-muted: #58635b;
  --taste-line: #e7ebe9;
  --taste-accent: #08872b;
  --taste-accent-ink: #ffffff;
  --taste-primary-deep: #0d6731;
  --taste-primary-bright: #5fed83;
  --taste-quote-green: #23ea57;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `Plus Jakarta Sans` — 16px / w400 / lh 24px / ls 0.24px
- **display-hero:** `Plus Jakarta Sans` — 56px / w440 / lh 61.6px
- **heading-xl:** `Plus Jakarta Sans` — 40px / w460 / lh 48px
- **heading-section:** `Plus Jakarta Sans` — 40px / w400 / lh 48px
- **heading-lg:** `Plus Jakarta Sans` — 34px / w460 / lh 44.2px
- **quote-lg:** `Plus Jakarta Sans` — 32px / w480 / lh 43.2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, md: `6px`, lg: `8px`, xl: `12px`, xxl: `24px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button-lg}`, `{rounded.md}`, padding 6px 20px, 43px tall, transparent 1px border; `button-secondary` sits to its right.
- `{colors.primary}` fill, `{colors.on-primary}` `{typography.button-lg}` label, `{rounded.md}`, padding 6px 20px, 43px tall, 367px wide, filling the column.

## Do & Avoid
- Use `button-primary` in `{colors.primary}` for the single main action of every hero, tier and banner, on light and dark pages.
- Pair it with `button-secondary` (or `button-secondary-dark` on black), a translucent grey slab with a 1px `{colors.hairline}` border.
- Frame content in `grid-frame` cells that share 1px `{colors.hairline-soft}` borders instead of spacing cards apart.
- Set statistics in `{typography.stat-md}` or `{typography.stat-lg}` mono numerals coloured `{colors.primary}`.
- The reference used uppercase labels with a small green accent square; prefer sentence-case headings and whitespace unless reconstructing an exact reference.
