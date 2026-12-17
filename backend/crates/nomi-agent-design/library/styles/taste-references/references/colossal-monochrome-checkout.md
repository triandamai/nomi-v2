# Taste Card: Colossal Monochrome Checkout
- **Category:** Fintech & Commerce | **Archetype:** bold-color | **Mode:** light | **Fonts:** Inter
- **Best For:** consumer payment apps, checkout flows, bold monochrome typography with full-bleed bands

An analysis of this design language — a monochrome-first marketing system where black ink and white canvas carry colossal this system Pro headlines at weight 900, and color arrives as full-bleed surface moments. sky-blue hero and ticker bands, a royal-blue...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #000000;
  --taste-ink-muted: #545d68;
  --taste-line: #929496;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-canvas-soft: #f0f2f9;
  --taste-sky: #60cdff;
  --taste-royal: #002991;
  --taste-navy: #001c64;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 96px / w900 / lh 1.0
- **caption:** `Inter` — 12px / w500 / lh 1.4
- **display-mega:** `Inter` — 149px / w900 / lh 1.0
- **heading-xl:** `Inter` — 61px / w900 / lh 1.05
- **heading-lg:** `Inter` — 39px / w900 / lh 1.1
- **heading-md:** `Inter` — 31px / w900 / lh 1.15

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `12px`, lg: `16px`, xl: `25px`, xxl: `32px`.
- **Base unit**: 8px with a 4px half-step.
- **Tokens**: `{spacing.xxs}` 4 · `{spacing.xs}` 8 · `{spacing.sm}` 12 · `{spacing.md}` 16 · `{spacing.lg}` 20 · `{spacing.xl}` 24
- `{colors.primary}` fill, `{colors.on-primary}` label, 3px solid black ring, `{rounded.xxl}`, padding 12×28.8, `{typography.body-strong}`.
- `{colors.canvas}` fill, `{colors.ink}` label, the same emphatic 3px black ring and geometry — only the fill flips.

## Do & Avoid
- Let this system Pro 900 do the talking — poster-scale headlines with tracking 0, sized by register (`{typography.display-mega}` → `{typography.heading-md}`).
- Use color as full-bleed surface: `{colors.sky}`, `{colors.royal}`, and `{colors.primary}` bands — never as small decorative accents.
- Keep the 3px black ring on both hero button fills; the ring IS the button identity at `{rounded.xxl}`.
- Reserve `{rounded.pill}` capsules for the everyday CTA tier and keep their labels in `{typography.body-strong}`.
- Mask photography at `{rounded.lg}`/`{rounded.giant}` and let it run full-bleed inside cards.
