# Taste Card: Motion Black Cobalt Builder
- **Category:** Design & Creative | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** website builders, interactive landing studios, stark black with vivid blue CTAs

A confident dark-canvas builder marketing site that treats the page like a working artboard — pure black surfaces, white display type set in GT Walsheim Medium with aggressive negative tracking, and a single confident blue (#0099ff) reserved for hyperlinks...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #090909;
  --taste-surface: #141414;
  --taste-surface-2: #1c1c1c;
  --taste-ink: #ffffff;
  --taste-ink-muted: #999999;
  --taste-line: #262626;
  --taste-accent: #ffffff;
  --taste-accent-ink: #000000;
  --taste-success: #22c55e;
  --taste-accent-blue: #0099ff;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 10px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 85px / w500 / lh 0.95 / ls -4.25px
- **display-lg:** `Inter` — 62px / w500 / lh 1.00 / ls -3.1px
- **headline:** `Inter` — 22px / w700 / lh 1.20 / ls -0.8px
- **body:** `Inter` — 15px / w400 / lh 1.30 / ls -0.15px
- **button:** `Inter` — 14px / w500 / lh 1.0 / ls -0.14px
- **caption:** `Inter` — 13px / w500 / lh 1.20 / ls -0.13px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `10px`, lg: `15px`, xl: `20px`, xxl: `30px`.
- **Gradient spotlight cards** are the dominant depth device — color saturation against black canvas substitutes for shadow-driven elevation.
- **Layered product mockups** (browser frames containing live this system-built sites) sit inside `{colors.surface-1}` cards with the level-2 light-edge treatment.
- **Base unit**: 5px (this system uses non-standard 5/10/15/20/30 increments rather than the more common 4/8/16/24).
- **Tokens (front matter)**: `{spacing.hair}` 1px · `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 15px · `{spacing.lg}` 20px · `{spacing.xl}` 30px ·...

## Do & Avoid
- Reserve `{colors.primary}` (white) and `{colors.canvas}` (near-black) as the system's two anchor surfaces. Every band of the page chooses one or the other.
- Push display-size letter-spacing aggressively negative — `{typography.display-xxl}` at -5.5px is the brand signature, not a stylistic accident.
- Use `{colors.accent-blue}` only for hyperlinks, focus rings, and selected indicators. Never as a background or button fill.
- Drop one or two `gradient-spotlight-card` variants into a card grid; they are the brand's atmosphere device. Don't overdo it — three or more in the same viewport reads as a moodboard,...
- Compose every CTA as a pill (`{rounded.pill}`); secondary actions live as charcoal pills, never as bordered this system buttons.
