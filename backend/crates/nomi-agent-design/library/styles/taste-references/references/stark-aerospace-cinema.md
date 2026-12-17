# Taste Card: Stark Aerospace Cinema
- **Category:** Media & Consumer | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** aerospace & deep-tech launches, full-bleed dark photography, uppercase tracking and hairline borders

An inspired interpretation of Spasex's design language — a mission-oriented aerospace brand built on pure black canvas, full-bleed photographic and video heroes of rockets and Mars landscapes, and uppercase D-DIN display type set in tight vertical leading....

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #000000;
  --taste-ink: #000000;
  --taste-line: #3a3a3f;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-on-primary-mute: #f0f0fa;
  --taste-canvas-night-soft: #0a0a0a;
  --taste-hairline-on-light: #e0e0e8;
  --taste-link-blue-fallback: #0000ee;
  --taste-ink-mute: #5a5a5f;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 16px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 60px / w700 / lh 1.2 / ls 1.2px
- **display-lg:** `Inter` — 48px / w700 / lh 1.25 / ls 0.96px
- **caption:** `Inter` — 13.008px / w400 / lh 1.5
- **display-xxl:** `Inter` — 80px / w700 / lh 0.95 / ls 1.6px
- **body-lg:** `Inter` — 16px / w400 / lh 1.7 / ls 0.32px
- **body-md:** `Inter` — 16px / w400 / lh 1.5 / ls 0.32px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `8px`, md: `16px`, pill: `32px`, full: `9999px`.
- **Base unit**: 8px (with denser sub-units 4 / 12 / 16 / 18 / 24).
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 18px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.huge}` 48px.
- Background `{colors.canvas-night}` (transparent against the photographed canvas), 1px solid `{colors.on-primary}` border, text `{colors.on-primary}`, type `{typography.button-cap}`...
- Background `{colors.canvas-light}` (transparent against light canvas), 1px solid `{colors.ink}` border, text `{colors.ink}`, otherwise identical.

## Do & Avoid
- Use full-bleed photography or autoplaying video as the dominant decorative element on every marketing band.
- Render display tiers in uppercase D-DIN-Bold with positive 0.96–1.6px letter-spacing — the wide tracking is the signature.
- Use a single `{button-this system-on-dark}` per band — the brand does NOT show two CTAs side by side on marketing surfaces.
- Pair every photograph with type that respects the imagery — no scrims, clean surfaces, no overlays. Grade the photo, not the canvas.
- Keep nav overlay-style (transparent, white-on-image) on marketing pages.
