# Taste Card: Editorial Letter Browser
- **Category:** Productivity & SaaS | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** personal manifestos, launch letters, consumer software storytelling with warm serif

An analysis of Arc's design language — a single-page farewell letter that opens on a near-black band of handwritten signatures, tears along a scalloped edge into a white page, and sets soft Newsreader serif headlines over feather-light ABC this system...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f7;
  --taste-ink: #000000;
  --taste-ink-muted: #919191;
  --taste-line: #e3e3e3;
  --taste-accent: #0b0b0b;
  --taste-accent-ink: #ffffff;
  --taste-button-smoke: #282828;
  --taste-surface-toggle: #f4f4f4;
  --taste-hairline-bar: #e7e7e7;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 76px / w600 / lh 86.64px / ls -4.33px
- **body:** `Inter` — 20px / w350 / lh 29px / ls -0.4px
- **button:** `Inter` — 18px / w350 / lh 18px / ls -0.36px
- **heading-lg:** `Inter` — 64px / w600 / lh 72.96px / ls -3.65px
- **heading-md:** `Inter` — 48px / w600 / lh 55.2px / ls -1.92px
- **letter-title:** `Inter` — 38px / w350 / lh 49.02px / ls -1.14px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `5px`, sm: `8px`, md: `12px`, xl: `32px`, pill: `60px`.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 9px · `{spacing.sm}` 16px · `{spacing.md}` 24px · `{spacing.lg}` 32px · `{spacing.xl}` 72px · `{spacing.xxl}` 100px · `{spacing.section}`...
- Small steps live inside controls (4px track padding, 9 by 16px tabs, 24px button sides); large steps open sections (116px above timeline and features, 150px above questions, 100px above...
- Background `{colors.button-smoke}`, text `{colors.on-primary}`, type `{typography.button-pill}`, rounded `{rounded.pill}`, padding 14px 24px 16px 24px, height 50px.
- Background `{colors.canvas}`, text `{colors.ink}`, 1px `{colors.ink}` ring, type `{typography.button}`, rounded `{rounded.md}`, padding 0px 24px, height 60px.

## Do & Avoid
- Set headings in Newsreader at 600 with tight tracking, in `{colors.ink-soft}`.
- Keep copy in ABC this system at 350; use 400 only for inline emphasis.
- Put supporting text in `{colors.ink-muted}` and quieter labels in `{colors.ink-subtle}`.
- Mark selection with the `{colors.primary}` capsule inside a pale `{rounded.full}` track.
- Use `button-outline` with the Dia glyph for download and import, paired with `button-this system`.
