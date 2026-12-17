# Taste Card: Forest Lime Remittance
- **Category:** Fintech & Commerce | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Inter
- **Best For:** cross-border transfers, currency converters, clear fee calculators with bright green accent

An inspired interpretation of this design language — a global money-transfer brand whose surface combines an unusually heavy near-black display sans (weight 900 at 64–126 px) with a vivid lime-green brand accent, sage-tinted surface neutrals, and rounded...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #0e0f0c;
  --taste-accent: #9fe870;
  --taste-accent-ink: #0e0f0c;
  --taste-success: #2ead4b;
  --taste-warning: #ffd11a;
  --taste-danger: #d03238;
  --taste-primary-active: #cdffad;
  --taste-primary-neutral: #c5edab;
  --taste-primary-pale: #e2f6d5;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 64px / w900 / lh 54.4px
- **display-lg:** `Inter` — 47px / w400 / lh 70.5px / ls -0.108px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **display-mega:** `Inter` — 126px / w900 / lh 107.1px
- **display-xxl:** `Inter` — 96px / w900 / lh 81.6px
- **display-md:** `Inter` — 40px / w900 / lh 34px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `8px`, md: `12px`, lg: `16px`, xl: `24px`, pill: `9999px`.
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 24 px · `{spacing.2xl}` 32 px ·...
- **Section padding**: bands use `{spacing.3xl}` 48 px top/bottom on desktop.
- Background `{colors.primary}`, text `{colors.on-primary}`, label `{typography.button-md}`, padding `{spacing.md} {spacing.xl}`, shape `{rounded.xl}` 24 px.
- Background `{colors.canvas-soft}`, text `{colors.ink}`, same typography / padding / shape.

## Do & Avoid
- Reserve `{colors.primary}` accent green for every primary CTA. The lime-green pill IS the brand's conversion signature.
- Set hero headlines in `{typography.display-mega}` / `{typography.display-xl}` Sans weight 900. Never lighter.
- Use `{rounded.xl}` 24 px for buttons and cards. The generous radius is the brand's friendliness signature.
- Cycle page surfaces in `{colors.canvas-soft}` sage canvas → `{colors.canvas}` white cards. Surface contrast carries elevation.
- Use the full semantic palette (positive / warning / negative) for in-product status — never repurpose accent green as success indicator since it IS the brand CTA.
