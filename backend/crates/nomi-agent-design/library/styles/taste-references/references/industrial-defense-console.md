# Taste Card: Industrial Defense Console
- **Category:** Enterprise & Automotive | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** mission-critical data platforms, dark industrial ops dashboards, crisp monospace telemetry

This system is enterprise software for governments, defense organizations, and industrial operators that ship software with consequence. The visual system is unapologetically editorial — declarative manifesto headlines set in atmospheric light-gray...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #1e2124;
  --taste-ink: #1e2124;
  --taste-ink-muted: #aaaaaa;
  --taste-line: #aaaaaa;
  --taste-accent: #1e2124;
  --taste-accent-ink: #ffffff;
  --taste-danger: #ff4136;
  --taste-primary-deep: #1e1f2b;
  --taste-tone-1: #2b5945;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 80px / w400 / lh 0.97 / ls -3.4px
- **display-lg:** `Inter` — 50px / w400 / lh 1.0 / ls -1px
- **display-marquee:** `Inter` — 180px / w400 / lh 1.0 / ls -10px
- **display-md:** `Inter` — 68px / w400 / lh 1.2 / ls -2.72px
- **display-sm:** `Inter` — 48px / w400 / lh 1.33 / ls -2px
- **heading-lg:** `Inter` — 34px / w400 / lh 1.06 / ls -1.7px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xxs: `2px`, xs: `3px`, sm: `4px`, md: `6px`, pill: `60px`, full: `9999px`.
- **Cinematic photography** carries depth on the platform pages. The Gotham hero uses a near-black canvas with a low-contrast tactical photograph (red LED clocks, dark machinery) where the...
- **The marquee inside featured product cards** is a depth signature: huge `{typography.display-marquee}` text in `{colors.on-dark}` runs across a `{colors.surface-dark}` field with an...
- **Base unit**: 8px (with parallel sub-scales at 5px and 10px for micro-tuning).
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 15px · `{spacing.base}` 20px · `{spacing.lg}` 24px · `{spacing.xl}` 30px ·...

## Do & Avoid
- Reserve `{colors.accent}` Forest Green for the `{components.category-marker}` dot and the chevron logo glyph only. If green appears anywhere else per viewport, neutralize it.
- Set every hero declaration in `{colors.silver}` light-gray rather than `{colors.ink}`. The atmospheric voice is what makes the brand recognizable; setting hero copy at full contrast...
- Crash letter-spacing negative as the size grows. At 80px display use `-3.4px`; at 180px use `-10px`. The relationship is roughly 5–6% of size.
- Use the decimal-numbered `{components.index-divider-row}` for any structured list (products, roles, sections, principles). The numbering is the brand voice.
- Pair every list row with a `{components.category-marker}` dot + `{typography.caption-uc}` uppercase label when categorizing content.
