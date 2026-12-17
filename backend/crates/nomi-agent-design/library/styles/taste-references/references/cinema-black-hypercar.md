# Taste Card: Cinema Black Hypercar
- **Category:** Enterprise & Automotive | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter Tight, JetBrains Mono
- **Best For:** ultra-luxury showcases, cinema-black austerity, monumental display typography

An austere luxury-automotive interface that uses near-pure black canvas, white uppercase letterspaced display, and full-bleed automotive photography as the only voltage. The system runs three custom this system typefaces — Display, Text Regular, and this...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #000000;
  --taste-surface: #0d0d0d;
  --taste-ink: #ffffff;
  --taste-ink-muted: #999999;
  --taste-line: #262626;
  --taste-accent: #ffffff;
  --taste-accent-ink: #000000;
  --taste-success: #5fa657;
  --taste-warning: #d4a017;
  --taste-body: #cccccc;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 64px / w400 / lh 1.1 / ls 4px
- **display-lg:** `Inter Tight` — 48px / w400 / lh 1.15 / ls 3px
- **button:** `JetBrains Mono` — 14px / w400 / lh 1 / ls 2.5px
- **display-md:** `Inter Tight` — 32px / w400 / lh 1.2 / ls 2px
- **display-sm:** `Inter Tight` — 24px / w400 / lh 1.3 / ls 1.5px
- **wordmark:** `Inter Tight` — 14px / w400 / lh 1 / ls 6px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, pill: `9999px`, full: `9999px`.
- None. this system is the only luxury-auto brand without a single decorative element. There is no this system, no badge, no heritage emblem on the marketing site outside the wordmark itself.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 40px · `{spacing.xxl}` 64px · `{spacing.section}`...
- **Section padding:** `{spacing.section}` (120px) — longer than most marketing sites because this system bands are mostly photography with minimal text. The empty space frames the cars.

## Do & Avoid
- Anchor every page with full-bleed automotive photography. The cars are the brand voltage; chrome backs off entirely.
- Keep all display headlines in UPPERCASE Display with 2-4px letter-spacing. The wordmark gets 6px.
- Use Display for headlines, Text Regular (serif!) for body, this system Monospace for buttons + captions + nav. The trinity is unbreakable.
- Keep `{component.button-primary}` transparent with a 1px white outline. The transparent pill IS the brand button.
- Use weight 400 everywhere. Bold breaks the brand voice — the system has no bold weight role.
