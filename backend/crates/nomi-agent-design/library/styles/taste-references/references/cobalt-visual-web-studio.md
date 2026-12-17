# Taste Card: Cobalt Visual Web Studio
- **Category:** Design & Creative | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** visual web platforms, agency marketing sites, dark canvas with bold cobalt blue actions

An inspired interpretation of this design language — a visual web development platform whose surface contrasts a deep near-black `#080808` primary against a generous white canvas, broken by a five-stop chromatic accent system (purple / pink / blue / orange...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #080808;
  --taste-line: #d8d8d8;
  --taste-accent: #080808;
  --taste-accent-ink: #ffffff;
  --taste-ink-strong: #222222;
  --taste-body: #363636;
  --taste-body-mid: #5a5a5a;
  --taste-mute: #898989;
  --taste-mute-soft: #ababab;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 56px / w600 / lh 58.24px
- **display-lg:** `Inter` — 44.8px / w600 / lh 46.6px
- **caption:** `Inter` — 12.8px / w550 / lh 15.36px
- **display-xxl:** `Inter` — 80px / w600 / lh 83.2px / ls -0.8px
- **display-md:** `Inter` — 32px / w500 / lh 41.6px
- **display-sm:** `Inter` — 24px / w500 / lh 31.2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `8px`, full: `9999px`.
- The chromatic category cards (full-saturation purple / pink / blue / orange / green fills) provide visual depth through pure colour contrast against the white canvas.
- Layered shadow recipes are the brand's only true atmospheric effect — they're 5-stop drop-shadow stacks with very low individual opacities.
- **Base unit**: 4 px (with frequent 0.4 / 0.8 sub-multiples for fine padding).
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 20 px · `{spacing.2xl}` 24 px ·...

## Do & Avoid
- Reserve `{colors.primary}` (`#080808`) for every primary CTA, every heading, and every wordmark. Near-black is the conversion colour.
- Use the five chromatic accents (purple / pink / blue / orange / green) as full-fill category cards, NOT as button backgrounds.
- Set hero headlines in `{typography.display-xxl}` weight 600 with `-0.8 px` tracking.
- Pair the proprietary WF Visual Sans family across every typographic role.
- Use `{rounded.sm}` 4 px for buttons, `{rounded.md}` 8 px for cards. The brand never uses pill CTAs.
