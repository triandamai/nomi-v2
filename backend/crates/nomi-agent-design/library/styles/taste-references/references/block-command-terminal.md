# Taste Card: Block Command Terminal
- **Category:** Developer Tools & IDEs | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter, Instrument Serif
- **Best For:** modern terminals, command block workspaces, dark developer productivity apps

An inspired interpretation of this design language — an agentic terminal-and-development-environment brand whose surface is a warm near-charcoal canvas (a tint warmer than pure black), broken only by clean Inter typography, the occasional Instrument Serif...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #2b2622;
  --taste-ink: #f7f5f0;
  --taste-line: #3f3a36;
  --taste-accent: #f7f5f0;
  --taste-accent-ink: #2b2622;
  --taste-body: #c9c0ad;
  --taste-body-strong: #dad2c1;
  --taste-mute: #aea69c;
  --taste-canvas-soft: #383330;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 4px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 64px / w400 / lh 70.4px / ls -1.6px
- **display-lg:** `Inter` — 48px / w400 / lh 52.8px / ls -1.2px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **display-md:** `Inter` — 32px / w500 / lh 40px / ls -0.8px
- **display-sm:** `Inter` — 24px / w500 / lh 32px / ls -0.4px
- **display-serif:** `Instrument Serif` — 48px / w400 / lh 52px / ls -0.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xxs: `1px`, xs: `2px`, sm: `3px`, md: `4px`, lg: `6px`.
- **Base unit**: 4 px (with occasional 10 px and 6 px values for button padding).
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 10 px · `{spacing.lg}` 16 px · `{spacing.xl}` 24 px · `{spacing.2xl}` 32 px ·...
- Background `{colors.primary}` (off-white), text `{colors.on-primary}` (warm dark), label `{typography.button-md}`, padding `{spacing.sm} {spacing.lg}`, shape `{rounded.sm}` 3 px. Tight.
- Background `{colors.canvas}`, text `{colors.ink}`, no border, same typography / shape.

## Do & Avoid
- Reserve `{colors.primary}` off-white for primary CTA pills and default text. There is no chromatic accent.
- Use tight `{rounded.sm}` 3 px or `{rounded.md}` 4 px button radii. The brand never uses generous pills for CTAs.
- Set hero headlines in Inter weight 400 with `-1.6 px` tracking. The brand reads as quietly confident.
- Pair Inter (sentence-case) with DM Mono (code blocks, terminal mockups).
- Keep the warm-dark canvas tone — pure black breaks the brand's identity.
