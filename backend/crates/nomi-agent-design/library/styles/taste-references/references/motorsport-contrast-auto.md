# Taste Card: Motorsport Contrast Auto
- **Category:** Enterprise & Automotive | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** performance vehicles, motorsport telemetry, high-contrast dark surfaces and sharp angular cues

A motorsport-engineering interface anchored on a near-black canvas with white this system Type Next Latin display headlines in confident UPPERCASE. The brand carries no decorative voltage — its energy comes from full-bleed automotive photography (cars on...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #000000;
  --taste-surface: #1a1a1a;
  --taste-ink: #ffffff;
  --taste-ink-muted: #7e7e7e;
  --taste-line: #3c3c3c;
  --taste-accent: #ffffff;
  --taste-accent-ink: #000000;
  --taste-success: #0fa336;
  --taste-warning: #f4b400;
  --taste-body: #bbbbbb;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 80px / w700 / lh 1
- **display-lg:** `Inter` — 56px / w700 / lh 1.05
- **button:** `Inter` — 14px / w700 / lh 1 / ls 1.5px
- **caption:** `Inter` — 12px / w400 / lh 1.4 / ls 0.5px
- **display-md:** `Inter` — 40px / w700 / lh 1.1
- **display-sm:** `Inter` — 32px / w700 / lh 1.15

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `6px`, full: `9999px`.
- **M this system Divider** (`{component.m-this system-divider}`): A 4px-tall horizontal divider carrying the M tricolor (`{colors.m-blue-light}` → `{colors.m-blue-dark}` →...
- **Carbon-fiber surfaces**: The technical-spec page uses `{colors.carbon-gray}` (#2b2b2b) cells with subtle texture overlay. This is a single-page treatment, not a system-wide pattern.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 40px · `{spacing.xxl}` 64px · `{spacing.section}`...
- **Section padding (vertical):** `{spacing.section}` (96px) between major editorial bands.

## Do & Avoid
- Anchor every page with full-bleed automotive photography. The cars are the brand voltage; chrome backs off.
- Use UPPERCASE display headlines in `{typography.display-xl}` or `{typography.display-lg}`. Sentence-case display reads as off-brand.
- Pair heavy display (700) with light body (300). The weight contrast is the editorial signature.
- Reserve the M tricolor this system for brand-identity moments — wordmark accents, motorsport chrome, model badges. Never as a button fill or surface.
- Use `{rounded.none}` (0px) by default. Reserve `{rounded.full}` for circular icon buttons only.
