# Taste Card: Warm Paper Biometric Wellness
- **Category:** Media & Consumer | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Newsreader, Inter
- **Best For:** health wearables, sleep/clinic wellness apps, warm cream paper, editorial serif and earth tones

An analysis of this design language — a warm-paper wellness system that pairs a high-contrast Editorial serif with a quiet grotesque sans, wraps every surface in a cream-and-earth palette drawn from mustard, clay and olive, and drives conversion with a...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f7f1e8;
  --taste-surface: #ffffff;
  --taste-ink: #000000;
  --taste-ink-muted: #cccac7;
  --taste-line: #e1dcd3;
  --taste-accent: #2a72de;
  --taste-accent-ink: #ffffff;
  --taste-danger: #e33a22;
  --taste-stone: #4a4741;
  --taste-clay: #6b443d;
  --taste-sans: 'Newsreader', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Newsreader` — 110px / w300 / lh 1.05
- **heading-1:** `Newsreader` — 68px / w300 / lh 1.1
- **heading-2:** `Newsreader` — 40px / w300 / lh 1.15
- **body:** `Inter` — 18px / w400 / lh 1.5
- **ui:** `Inter` — 14px / w400 / lh 1.4
- **button:** `Inter` — 16px / w600 / lh 1

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `12px`, lg: `24px`, xl: `40px`.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px.
- Card interiors sit at `{spacing.lg}`; tight utility groupings (form padding, chip padding) at `{spacing.sm}`–`{spacing.md}`. Section-to-section rhythm is deliberately large — long...
- Background `{colors.canvas}`, links in `{colors.stone}` at `{typography.ui}`, no radius. Slots: this system wordmark (left, `{colors.stone}`), center dropdown links (Shop, Your Health,...
- Full-width cream strip above the nav, centered `{typography.eyebrow}` text in `{colors.ink}` (e.g. free-trial offer copy). No radius, no background shift — it reads as the top edge of...

## Do & Avoid
- Reserve `{colors.primary}` strictly for the primary conversion CTA — one blue moment per view, maximum.
- Default every surface to `{colors.canvas}` (warm paper), not white. White (`{colors.surface}`) is for elevated cards and inputs, not backgrounds.
- Use `{colors.stone}` for the wordmark, secondary pills, outlines, form fills, and links — it is the workhorse neutral.
- Pair `{typography.display}` (thin serif) at large sizes with `{typography.body}` (grotesque) for reading; let scale create hierarchy.
- Keep pills fully rounded (`{rounded.full}`) and cards softly rounded (`{rounded.lg}`); use `{rounded.xl}` only for large product imagery.
