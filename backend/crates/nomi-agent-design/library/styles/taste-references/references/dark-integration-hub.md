# Taste Card: Dark Integration Hub
- **Category:** Cloud & Data Infra | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** API integration platforms, agent connector catalogs, dark card grids

A developer-tools brand for AI-agent tool integration whose marketing surfaces lean into a dark, technical aesthetic with a single deep-electric-blue voltage (`#0007cd`). The page floor is near-black (`#0f0f0f`); cards float above on subtle gray-tinted...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #0f0f0f;
  --taste-surface: #181818;
  --taste-ink: #ffffff;
  --taste-ink-muted: #888888;
  --taste-line: #222222;
  --taste-accent: #0007cd;
  --taste-accent-ink: #ffffff;
  --taste-success: #33d17a;
  --taste-danger: #ff4d4d;
  --taste-primary-active: #0005a3;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 56px / w500 / lh 1.05 / ls -1.68px
- **display-lg:** `Inter` — 44px / w500 / lh 1.1 / ls -1.32px
- **button:** `Inter` — 14px / w500 / lh 1.0
- **caption:** `Inter` — 13px / w400 / lh 1.4
- **display-mega:** `Inter` — 72px / w500 / lh 1.05 / ls -2.16px
- **display-md:** `Inter` — 32px / w500 / lh 1.15 / ls -0.96px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- **Spotlight glow backdrops** — radial blue gradient centered behind hero content.
- **Terminal-pane brightness ladder** — 2×2 mockup uses canvas-deep outer + surface-card-elevated panes.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.base}` 16px · `{spacing.md}` 20px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}`...
- **Section padding:** `{spacing.section}` (96px) for major bands.

## Do & Avoid
- Reserve `{colors.primary}` for primary CTAs, wordmark, and spotlight glows.
- Use `{rounded.md}` (8px) for every CTA — not full pills.
- Use brightness-step ladder for elevation; avoid drop shadows.
- Pair every hero with a centered radial blue spotlight glow.
- Render code, CLI commands in JetBrains Mono via `{typography.code}`.
