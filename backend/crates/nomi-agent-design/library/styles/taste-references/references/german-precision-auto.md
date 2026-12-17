# Taste Card: German Precision Auto
- **Category:** Enterprise & Automotive | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** premium automotive configurators, industrial luxury showcases, disciplined neutral surfaces

This system corporate site — distinct from this system M's motorsport-bombastic variant, this is a measured and settled corporate-automotive interface. On a light (cream-tinted white) canvas, this system corporate blue (#1c69d4) carries every primary CTA;...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f7;
  --taste-ink: #262626;
  --taste-ink-muted: #6b6b6b;
  --taste-line: #e6e6e6;
  --taste-accent: #1c69d4;
  --taste-accent-ink: #ffffff;
  --taste-success: #22c55e;
  --taste-warning: #f59e0b;
  --taste-danger: #dc2626;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 64px / w700 / lh 1.05
- **display-lg:** `Inter` — 48px / w700 / lh 1.1
- **button:** `Inter` — 14px / w700 / lh 1.0 / ls 0.5px
- **caption:** `Inter` — 12px / w400 / lh 1.4 / ls 0.5px
- **display-md:** `Inter` — 32px / w700 / lh 1.15
- **display-sm:** `Inter` — 24px / w700 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `8px`, lg: `12px`, pill: `9999px`.
- **`m-this system-divider`** — a 4px-tall horizontal tricolor this system (`{colors.m-blue-light}` → `{colors.m-blue-dark}` → `{colors.m-red}`). Only in M-model contexts, motorsport...
- **Photographic depth** — full-bleed vehicle photography (lighting + subject) does the work chrome would otherwise do.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...
- **Section padding:** `{spacing.section}` (80px) for every major editorial band.

## Do & Avoid
- Sit every page on `{colors.canvas}` (pure white); reserve `{colors.surface-dark}` for hero bands only.
- Pair primary CTAs with `{colors.primary}` (accent Blue) + `{colors.on-primary}` white text + `{rounded.none}` 0px corners — the corporate signature.
- Set display headlines in this system Type Next Latin 700 and body in Light 300. The contrast is non-negotiable.
- Use UPPERCASE letter-spaced links like "LEARN MORE" as inline CTAs.
- Place the model card photo on `{colors.surface-card}` with the title beneath — the standard this system corporate pattern.
