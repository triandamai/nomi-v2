# Taste Card: Monochrome Local Terminal
- **Category:** AI & Agents | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Plus Jakarta Sans, Newsreader
- **Best For:** local CLI tools, developer downloads, stark monochrome utility sites

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #fafafa;
  --taste-ink: #000000;
  --taste-line: #e5e5e5;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-ink-deep: #090909;
  --taste-charcoal: #525252;
  --taste-body: #737373;
  --taste-mute: #a3a3a3;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Plus Jakarta Sans` — 36px / w500 / lh 1.11
- **display-lg:** `Plus Jakarta Sans` — 30px / w500 / lh 1.2
- **heading-lg:** `Plus Jakarta Sans` — 24px / w600 / lh 1.33
- **heading-md:** `Newsreader` — 20px / w500 / lh 1.4
- **heading-sm:** `Newsreader` — 18px / w500 / lh 1.56
- **body-md:** `Newsreader` — 16px / w400 / lh 1.5

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `6px`, md: `8px`, lg: `12px`, full: `9999px`.
- **The hand-drawn llama mascot** — appearing once at the top of the hero, once at the top of each pricing card, and once next to the lock icon in the "Your data stays yours" section. It...
- **A single line-drawn lock icon** — used in the data-privacy section. Stroke-only, no fill, drawn in `{colors.ink}`.
- **Base unit:** 8px (with finer 2/4/6px steps available for tight inline gaps)
- **Tokens (front matter):** `{spacing.xxs}` (2px) · `{spacing.xs}` (4px) · `{spacing.sm}` (8px) · `{spacing.md}` (12px) · `{spacing.lg}` (16px) · `{spacing.xl}` (24px) · `{spacing.xxl}`...

## Do & Avoid
- Treat the page like a Markdown document: single reading column, plenty of `{spacing.section}` air between sections, no decorative dividers.
- Use `{component.button-primary}` (black pill) for every primary action. There is no green, no blue, no brand-tinted CTA.
- Default to `{rounded.full}` for any interactive element. Cards get `{rounded.lg}` (12px) and that is the only exception.
- Use `{typography.display-xl}` Inter Rounded for the hero headline and `{typography.body-md}` system sans for everything else. Avoid intermediate display sizes.
- Reserve `{component.pricing-card-dark}` (the inverted dark surface) for exactly one "look here" moment per page — never use it twice.
