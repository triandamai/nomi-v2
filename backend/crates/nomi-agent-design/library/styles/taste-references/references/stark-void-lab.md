# Taste Card: Stark Void Lab
- **Category:** AI & Agents | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** frontier tech labs, stark monochrome launches, high-contrast dark typography

An inspired interpretation of this design language — Elon Musk's frontier-AI company whose web surface is a strict near-black canvas broken only by white pill outlines, occasional warm sunset / dusk gradient accents, a custom geometric sans (Inter) for...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #0a0a0a;
  --taste-surface: #191919;
  --taste-ink: #ffffff;
  --taste-line: #212327;
  --taste-accent: #ffffff;
  --taste-accent-ink: #0a0a0a;
  --taste-accent-hover: #fafaf7;
  --taste-body: #dadbdf;
  --taste-body-mid: #7d8187;
  --taste-canvas-soft: #1a1c20;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 96px / w400 / lh 96px / ls -2.4px
- **display-lg:** `Inter` — 72px / w400 / lh 72px / ls -1.8px
- **display-md:** `Inter` — 48px / w400 / lh 48px / ls -1.2px
- **display-sm:** `Inter` — 32px / w400 / lh 36px / ls -0.6px
- **display-xs:** `Inter` — 20px / w400 / lh 28px
- **body-lg:** `Inter` — 18px / w400 / lh 28px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `8px`, pill: `9999px`, full: `9999px`.
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 24 px · `{spacing.2xl}` 32 px ·...
- **Section padding**: hero / content bands at `{spacing.4xl}` 64 px on desktop.
- Background `{colors.primary}` white, text `{colors.on-primary}` near-black, 1 px solid white border, label `{typography.button-md}`, padding `{spacing.xs} {spacing.md}`, shape...
- Background `{colors.canvas}` (transparent in practice — `rgba(0,0,0,0)`), text `{colors.ink}` white, 1 px solid `{colors.hairline}` border (translucent white at runtime), same typography...

## Do & Avoid
- Reserve `{colors.canvas}` (`#0a0a0a`) as the only page surface. The brand is dark-canvas only.
- Set hero headlines in `{typography.display-xl}` Inter weight 400 with `-2.4 px` tracking. The precision IS the voice.
- Use `{rounded.pill}` 9999 px on every interactive element. The pill is the brand.
- Pair Inter (sentence-case) with GeistMono UPPERCASE (eyebrows, labels, metric counters).
- Use white-translucent borders for outline buttons — the brand never uses solid white borders on its outline pill.
