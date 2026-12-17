# Taste Card: Masonry Visual Discovery
- **Category:** Media & Consumer | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Inter
- **Best For:** visual bookmarking, recipe/moodboard feeds, masonry photo grids with red save pills

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #e5e5e0;
  --taste-surface: #fbfbf9;
  --taste-ink: #000000;
  --taste-line: #dadad3;
  --taste-accent: #e60023;
  --taste-accent-ink: #ffffff;
  --taste-success: #103c25;
  --taste-danger: #9e0a0a;
  --taste-primary-pressed: #cc001f;
  --taste-ink-soft: #211922;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 16px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 70px / w600 / lh 1.1 / ls -1.2px
- **display-lg:** `Inter` — 44px / w700 / lh 1.15 / ls -0.8px
- **heading-xl:** `Inter` — 28px / w700 / lh 1.2 / ls -1.2px
- **heading-lg:** `Inter` — 22px / w600 / lh 1.25
- **heading-md:** `Inter` — 18px / w600 / lh 1.3
- **body-md:** `Inter` — 16px / w400 / lh 1.4

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `8px`, md: `16px`, lg: `32px`, full: `9999px`.
- **Pin photography** carries cinematic depth through composition (food photography, fashion close-ups, interior shots) — the design lets each tile's image speak rather than adding chrome...
- **Category tile thumbnails** in the home page's feature rows use this system own pin imagery as composition assets, often with a small `{component.pin-overlay-pill}` ("Cherry red",...
- **Base unit:** 8px (with finer 4/6/7px steps available for tight inline gaps in pill buttons and chips).
- **Tokens (front matter):** `{spacing.xxs}` (4px) · `{spacing.xs}` (6px) · `{spacing.sm}` (8px) · `{spacing.md}` (12px) · `{spacing.lg}` (16px) · `{spacing.xl}` (24px) · `{spacing.xxl}`...

## Do & Avoid
- Reserve `{colors.primary}` (accent Red) for primary CTAs, the active-tab indicator, and the brand wordmark only. It is never decorative.
- Use `{rounded.md}` (16px) on every interactive element and standard card; reserve `{rounded.lg}` (32px) for large pin cards and modals; reserve `{rounded.full}` for circular elements...
- Stage every pin image inside a `{component.pin-card}` with no internal padding — the photograph IS the card.
- Stack content sections at `{spacing.section}` (64px) rhythm; tighten pin grids to `{spacing.sm}` (8px) gutters so imagery effectively touches.
- Use `{component.pin-overlay-pill}` to anchor a search-term tag in the corner of a category-tile pin photograph — the system's signature decorative gesture.
