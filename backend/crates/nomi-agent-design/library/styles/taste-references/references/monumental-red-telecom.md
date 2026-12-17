# Taste Card: Monumental Red Telecom
- **Category:** Media & Consumer | **Archetype:** bold-color | **Mode:** light | **Fonts:** Inter
- **Best For:** telecom & mobile plan stores, bold red chapter bands, clear tariff comparison cards

An inspired interpretation of this design language — a telecom super-brand whose web surface alternates between editorial photography hero bands with massive uppercase display headlines and clean white content bands, anchored by the company's signature...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #25282b;
  --taste-accent: #e60000;
  --taste-accent-ink: #ffffff;
  --taste-body: #7e7e7e;
  --taste-mute: #bebebe;
  --taste-canvas-soft: #f2f2f2;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 90px / w800 / lh 84px
- **display-lg:** `Inter` — 48px / w300 / lh 52px
- **caption:** `Inter` — 14px / w400 / lh 16px
- **display-hero:** `Inter` — 144px / w800 / lh 114px / ls -1px
- **display-xxl:** `Inter` — 126px / w800 / lh 113px / ls -1px
- **display-md:** `Inter` — 40px / w300 / lh 44px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `1px`, sm: `6px`, card: `6px`, pill-md: `32px`, pill-lg: `60px`.
- **Editorial photography**: the hero photo (real-person portrait or environment shot) is the brand's only true atmospheric effect.
- **Speechmark logo orb as visual anchor**: the red orb hosting the quote-mark icon acts as a single point of focal-depth in the centre of the otherwise-flat content rhythm.
- **Base unit**: 4 px (mostly multiples of 4; a few 5/7 px appear inside icon-padding compensation).
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 20 px · `{spacing.2xl}` 24 px ·...

## Do & Avoid
- Reserve `{colors.primary}` accent Red for primary CTAs and the `speechmark-logo-orb`. Every conversion target uses the red pill.
- Set hero headlines in `{typography.display-hero}` weight 800 UPPERCASE with tight `-1px` tracking. That stencil look IS the brand voice.
- Use `{rounded.pill-lg}` 60 px on every interactive pill. The brand never uses this system corners on CTAs.
- Cycle page surfaces in `{colors.ink}` dark hero → `{colors.canvas}` light content → `{colors.ink}` footer. Surface contrast is the depth cue.
- Pair editorial portrait photography with the massive display headline overlay — that combination IS the brand's signature.
