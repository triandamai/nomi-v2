# Taste Card: Graphite Code IDE
- **Category:** Developer Tools & IDEs | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** code editors, AI developer IDEs, dark glass surface hierarchy, software showcases

An AI-first code editor whose marketing site reads like a quietly-confident developer-tools brand with a warm-cream editorial canvas (`#f7f7f4`) instead of the typical dark IDE atmosphere. Near-black warm ink (`#26251e`) carries body and display alike —...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f7f7f4;
  --taste-surface: #ffffff;
  --taste-ink: #26251e;
  --taste-ink-muted: #807d72;
  --taste-line: #e6e5e0;
  --taste-accent: #f54e00;
  --taste-accent-ink: #ffffff;
  --taste-success: #1f8a65;
  --taste-danger: #cf2d56;
  --taste-primary-active: #d04200;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter` — 36px / w400 / lh 1.2 / ls -0.72px
- **button:** `Inter` — 14px / w500 / lh 1.0
- **caption:** `Inter` — 13px / w400 / lh 1.4
- **display-mega:** `Inter` — 72px / w400 / lh 1.1 / ls -2.16px
- **display-md:** `Inter` — 26px / w400 / lh 1.25 / ls -0.325px
- **display-sm:** `Inter` — 22px / w400 / lh 1.3 / ls -0.11px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- **IDE-mockup cards** are the only "elevated" element. White card on cream canvas with internal pane structure mimicking the actual this system editor.
- **Timeline pastel pills** add chromatic depth without surface elevation.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.base}` 16px · `{spacing.md}` 20px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}`...
- **Section padding:** 80px.

## Do & Avoid
- Reserve `{colors.primary}` (accent Orange) for primary CTAs and brand wordmark.
- Keep display weight at 400. The editorial voice depends on this.
- Use the cream `{colors.canvas}` page floor — never pure white.
- Render every code surface (inline, blocks, IDE panes) in JetBrains Mono.
- Use timeline pastels only inside in-product agent visualizations — never as system action colors.
