# Taste Card: Aurora Geometric Auto
- **Category:** Enterprise & Automotive | **Archetype:** bold-color | **Mode:** light | **Fonts:** Space Grotesk
- **Best For:** modern EV & mobility showcases, crisp zero-radius buttons and vivid atmospheric accents

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f7;
  --taste-ink: #000000;
  --taste-line: #f2f2f2;
  --taste-accent: #ffed00;
  --taste-accent-ink: #000000;
  --taste-success: #8dc572;
  --taste-warning: #f0ad4e;
  --taste-danger: #be6464;
  --taste-primary-deep: #e6d200;
  --taste-sans: 'Space Grotesk', system-ui, -apple-system, sans-serif;
  --taste-radius: 4px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Space Grotesk` — 56px / w700 / lh 0.95
- **display-lg:** `Space Grotesk` — 40px / w700 / lh 0.95
- **caption:** `Space Grotesk` — 12px / w400 / lh 1.4
- **display-md:** `Space Grotesk` — 32px / w700 / lh 0.95
- **heading-lg:** `Space Grotesk` — 24px / w700 / lh 0.95
- **heading-md:** `Space Grotesk` — 20px / w700 / lh 0.95

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `3px`, md: `4px`, pill: `46px`, full: `9999px`.
- The R5 hero band uses an atmospheric mesh-gradient backdrop — purple-to-pink-to-yellow glow behind the car silhouette — that acts as the only true atmospheric depth in the system....
- E-TECH electric powertrain pages use a luminous magenta-to-violet gradient behind cutaway diagrams, reserved for the electric sub-brand.
- **Base unit**: 4px, with the working scale built on multiples of 4 and 8.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 20px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.xxxl}`...

## Do & Avoid
- Reserve `{colors.primary}` exclusively for primary CTAs, "yeni"/"NEW" badges, and at most one accent promo tile per band — `{component.promo-tile-yellow}` is intentionally rare.
- Pair `{colors.primary}` only with `{colors.on-primary}` text. Yellow + white is forbidden.
- Set everything in **Space Grotesk** — no secondary serif, no script, no decorative italic.
- Hold display headlines at `{typography.display-xl}` weight 700 with `lineHeight: 0.95` so they stack tightly on multi-line wraps.
- Use `{rounded.xs}` (2px) on every standard button — the near-flat corner is part of the brand.
