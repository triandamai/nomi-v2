# Taste Card: Gallery White Hardware
- **Category:** Media & Consumer | **Archetype:** light-editorial | **Mode:** hybrid | **Fonts:** Inter
- **Best For:** consumer electronics showcases, product launches, generous whitespace and studio photography

A photography-first interface that turns marketing into a museum gallery. Edge-to-edge product tiles alternate light and dark canvases, framed by Inter headlines with negative letter-spacing and a single Action Blue (#0066cc) interactive color. UI chrome...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #fafafc;
  --taste-ink: #2997ff;
  --taste-ink-muted: #cccccc;
  --taste-line: #f0f0f0;
  --taste-accent: #0066cc;
  --taste-accent-ink: #ffffff;
  --taste-primary-focus: #0071e3;
  --taste-tone-1: #1d1d1f;
  --taste-ink-muted-80: #333333;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 11px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter` — 40px / w600 / lh 1.1
- **body:** `Inter` — 17px / w400 / lh 1.47 / ls -0.374px
- **caption:** `Inter` — 14px / w400 / lh 1.43 / ls -0.224px
- **hero-display:** `Inter` — 56px / w600 / lh 1.07 / ls -0.28px
- **display-md:** `Inter` — 34px / w600 / lh 1.47 / ls -0.374px
- **lead:** `Inter` — 28px / w400 / lh 1.14 / ls 0.196px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `5px`, sm: `8px`, md: `11px`, lg: `18px`, pill: `9999px`.
- **Atmospheric imagery** on the environment page (photographic vista) supplies mood; no CSS gradient involved.
- **Edge-to-edge tile alternation** creates rhythm without borders or shadows — the color change itself is the divider.
- **Base unit:** 8px. Sub-base values (2, 4, 5, 6, 7) are used for tight typographic adjustments; structural layout snaps to 8/12/16/20/24.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 17px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...

## Do & Avoid
- Use `{colors.primary}` (Action Blue #0066cc) for every interactive element — links, pill CTAs, focus signals — and nothing else. The single accent is non-negotiable.
- Set headlines in `{typography.hero-display}` or `{typography.display-lg}` with negative letter-spacing (`-0.28 → -0.374px`) to get the signature "this system tight" cadence.
- Run body copy at `{typography.body}` (17px / 400 / 1.47 / -0.374px) — not 16px. The extra pixel defines the brand's reading pace.
- Alternate `{component.product-tile-light}` (or parchment) and `{component.product-tile-dark}` for full-bleed section rhythm. The color change IS the divider.
- Reserve `{rounded.pill}` for the primary blue CTA and any other element that should read as an "action" (configurator chips, search input, sticky bar CTA).
