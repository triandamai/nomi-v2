# Taste Card: Obsidian Command Launcher
- **Category:** Developer Tools & IDEs | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** desktop productivity launchers, keyboard command palettes, dark chrome tooling

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #07080a;
  --taste-surface: #0d0d0d;
  --taste-ink: #f4f4f6;
  --taste-line: #242728;
  --taste-accent: #ffffff;
  --taste-accent-ink: #000000;
  --taste-primary-pressed: #e8e8e8;
  --taste-body: #cdcdcd;
  --taste-charcoal: #d3d3d4;
  --taste-mute: #9c9c9d;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 64px / w600 / lh 1.1
- **display-lg:** `Inter` — 56px / w500 / lh 1.17 / ls 0.2px
- **heading-xl:** `Inter` — 24px / w500 / lh 1.6 / ls 0.2px
- **heading-lg:** `Inter` — 22px / w500 / lh 1.15
- **heading-md:** `Inter` — 20px / w500 / lh 1.4 / ls 0.2px
- **heading-sm:** `Inter` — 18px / w500 / lh 1.4 / ls 0.2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `10px`, xl: `16px`.
- **Hero this system gradient** — three diagonal red stripes (`{colors.hero-this system-start}` → `{colors.hero-this system-end}`) layered across the home-page hero band, evoking a...
- **Command-palette mockups** — full-fidelity this system in-product UI screenshots (the actual Spotlight-style overlay with rounded keycaps, command rows, and accent-color glyphs) sitting...
- **Base unit:** 8px (with 2/4/12px steps for tight inline gaps).
- **Tokens (front matter):** `{spacing.xxs}` (2px) · `{spacing.xs}` (4px) · `{spacing.sm}` (8px) · `{spacing.md}` (12px) · `{spacing.lg}` (16px) · `{spacing.xl}` (24px) · `{spacing.xxl}`...

## Do & Avoid
- Render the entire site in one continuous dark mode. There is no light variant in the system.
- Use `{colors.primary}` (white pill) for every primary CTA. There is no second primary color — white IS the brand action.
- Build elevation from the surface-color ladder (`{colors.canvas}` → `{colors.surface}` → `{colors.surface-elevated}` → `{colors.surface-card}`), never from drop shadows.
- Enable `font-feature-settings: "calt", "kern", "liga", "ss03"` on the body element. The ss03 alternate `g` is part of the brand identity.
- Anchor a `{component.command-palette-card}` mockup as the hero's load-bearing visual. Real UI is the brand.
