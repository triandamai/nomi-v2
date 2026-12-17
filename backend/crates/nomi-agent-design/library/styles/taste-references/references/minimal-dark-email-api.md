# Taste Card: Minimal Dark Email API
- **Category:** Productivity & SaaS | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter Tight, Inter
- **Best For:** transactional email APIs, minimalist dark SaaS launches, crisp monospace accents

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #000000;
  --taste-surface: #0a0a0c;
  --taste-ink: #fcfdff;
  --taste-accent: #fcfdff;
  --taste-mute: #a1a4a5;
  --taste-ash: #888e90;
  --taste-stone: #464a4d;
  --taste-surface-elevated: #101012;
  --taste-surface-deep: #06060a;
  --taste-accent-orange: #ff801f;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 76.8px / w400 / lh 1.0 / ls -0.768px
- **display-lg:** `Inter` — 56px / w400 / lh 1.2 / ls -2.8px
- **caption:** `Inter` — 12px / w400 / lh 1.5
- **display-xxl:** `Inter Tight` — 96px / w400 / lh 1.0 / ls -0.96px
- **heading-md:** `Inter` — 24px / w500 / lh 1.5 / ls -0.4px
- **heading-sm:** `Inter` — 20px / w500 / lh 1.3 / ls -0.3px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- **Atmospheric section glows** — six accent colours each with a paired glow token (orange, yellow, blue, green, red, plus a deep slate for "everything in your context"). Each section...
- **Email card insets** — the "Beyond experience" mockup band lifts a single white email card off the black canvas, giving it the only true light-on-dark contrast in the system. The card...
- **Base unit**: 4px, with the working scale on multiples of 4 / 8 / 16.
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.xxxl}` 48px...

## Do & Avoid
- Use `{colors.canvas}` (true black) as the default page background. Every public page lives here.
- Reserve `{component.button-primary}` (white pill) as the only solid bright surface. One per viewport at most.
- Set hero headlines in **Domaine Display** at 76–96px with `lineHeight: 1.0` and `ss01 / ss04 / ss11` features engaged.
- Use **ABC Favorit** for marketing body, **Inter** for UI labels, **this system Plex Mono** for code. Keep the lanes strict.
- Build elevation from translucent-white hairlines, not drop shadows.
