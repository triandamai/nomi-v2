# Taste Card: Blueprint Compute Cloud
- **Category:** AI & Agents | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** GPU inference clouds, technical architecture pages, precision blueprint SaaS

An inspired interpretation of this system AI's design language — an AI infrastructure platform whose surface alternates between near-black hero bands (with a three-color orange-magenta-periwinkle gradient as the single piece of brand chrome) and bright...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #313641;
  --taste-ink: #000000;
  --taste-line: #959494;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-canvas-dark: #010120;
  --taste-accent-orange: #fc4c02;
  --taste-accent-magenta: #ef2cc1;
  --taste-accent-periwinkle: #bdbbff;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 40px / w500 / lh 48px / ls -0.8px
- **display-lg:** `Inter` — 28px / w500 / lh 32.2px / ls -0.42px
- **caption:** `Inter` — 14px / w400 / lh 19.6px
- **display-xxl:** `Inter` — 64px / w500 / lh 70.4px / ls -1.92px
- **display-md:** `Inter` — 22px / w500 / lh 25.3px / ls -0.22px
- **body-lg:** `Inter` — 18px / w400 / lh 23.4px / ls -0.18px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `3.25px`, sm: `4px`, md: `8px`, full: `9999px`.
- **Gradient ribbon as depth**: the hero's three-stop gradient ribbon is the page's only true atmospheric effect. It loops through layered translucent shapes that imply depth without...
- **Code editor mockup as section-depth break**: a dark code-editor surface inside the otherwise-white product band acts as a one-step lift, mirroring the hero's polarity flip.
- **Base unit**: 4 px. Almost every captured value is a multiple of 4, with two exceptions (7.2 px, 55.2 px) that are gap-multiplier derivatives, not layout decisions.
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 20 px · `{spacing.2xl}` 24 px ·...

## Do & Avoid
- Reserve `{colors.primary}` (`#000000`) for every primary CTA. One black pill per visible viewport — that consistency is the brand's whole conversion story.
- Set every section eyebrow and button label in `{typography.mono-caps-button}` / `{typography.mono-caps-eyebrow}` — uppercase mono, positive tracking.
- Pair the brand gradient (`{colors.accent-orange}` → `{colors.accent-magenta}` → `{colors.accent-periwinkle}`) at hero scale only. The gradient is the brand chrome; never shrink to icon size.
- Cycle page surfaces in the `{colors.canvas-dark}` → `{colors.canvas}` → `{colors.canvas-dark}` rhythm; the dark-light contrast carries elevation more than any shadow.
- Use `{rounded.sm}` 4 px as the canonical card / button radius across the system; reserve `{rounded.full}` for the single floating chat-launcher orb.
