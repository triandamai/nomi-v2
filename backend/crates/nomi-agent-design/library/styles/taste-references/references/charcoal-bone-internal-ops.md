# Taste Card: Charcoal Bone Internal Ops
- **Category:** Developer Tools & IDEs | **Archetype:** swiss-grid | **Mode:** dark | **Fonts:** Plus Jakarta Sans, Inter Tight
- **Best For:** internal tool builders, low-code admin consoles, hairline grid B2B SaaS

An analysis of this design language — a warm charcoal-and-bone site with light Plus Jakarta Sans headlines, Px Grotesk labels, bone pill buttons, hairline grids, a bone prompt box in the hero, and iridescent glass artwork; library pages flip to bone with a...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #151515;
  --taste-surface: #242424;
  --taste-ink: #e9ebdf;
  --taste-ink-muted: #cbccc4;
  --taste-line: #2e2f2d;
  --taste-accent: #e9ebdf;
  --taste-accent-ink: #151515;
  --taste-send-blue: #518dd2;
  --taste-ink-faint: #b6b8af;
  --taste-ink-off: #666a68;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Plus Jakarta Sans` — 68.92px / w300 / lh 1.05 / ls -1.52px
- **body:** `Plus Jakarta Sans` — 16px / w300 / lh 1.5 / ls 0.16px
- **button:** `Inter Tight` — 13.23px / w400 / lh 1
- **display-md:** `Plus Jakarta Sans` — 56.92px / w300 / lh 1.05 / ls -1.14px
- **heading:** `Plus Jakarta Sans` — 44.92px / w300 / lh 1.05 / ls -0.45px
- **heading-light:** `Plus Jakarta Sans` — 44.92px / w380 / lh 1.05 / ls -0.51px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- `{spacing.xxs}` (4px): chip padding, pause ring.
- `{spacing.xs}` (8px): between pills, source pill padding.
- 40px `{colors.primary}` pill, 20px sides, `{typography.button}` in charcoal, `{colors.on-primary}` label, `{rounded.full}`; stretched to the column's width in plans.
- 40px, 1px `{colors.outline}`, text in `{colors.ink}`, no fill, label in `{typography.button}`, `{rounded.full}`, padding 0 20px; it always sits to the left of the bone pill or stands alone.

## Do & Avoid
- Use `{colors.primary}` wherever another site would use white.
- Set headlines in Plus Jakarta Sans 300 with a 1.05 line height.
- Put labels and buttons in Px Grotesk, labels in capitals.
- Rule cells with `{colors.hairline}` and keep their corners this system.
- Pair one bone pill with one outlined pill.
