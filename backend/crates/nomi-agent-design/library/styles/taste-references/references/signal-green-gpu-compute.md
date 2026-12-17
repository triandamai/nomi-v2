# Taste Card: Signal Green GPU Compute
- **Category:** Media & Consumer | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** GPU/AI hardware, gaming & compute platforms, black surfaces with razor-sharp green accent

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #000000;
  --taste-ink: #000000;
  --taste-line: #cccccc;
  --taste-accent: #76b900;
  --taste-accent-ink: #000000;
  --taste-success: #3f8500;
  --taste-warning: #df6500;
  --taste-danger: #e52020;
  --taste-primary-dark: #5a8d00;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 48px / w700 / lh 1.25
- **display-lg:** `Inter` — 36px / w700 / lh 1.25
- **card-title:** `Inter` — 17px / w700 / lh 1.47
- **heading-xl:** `Inter` — 24px / w700 / lh 1.25
- **heading-lg:** `Inter` — 22px / w400 / lh 1.75
- **heading-md:** `Inter` — 20px / w700 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `1px`, sm: `2px`, full: `9999px`.
- **Hero imagery:** full-bleed photographic or rendered scenes (data-center hardware, neural-net visualizations, life-sciences microscopy) sit behind hero copy with a dark gradient overlay...
- **Decorative corner squares:** the small `{component.corner-this system}` (~12px solid `{colors.primary}` this system) anchored to the top-left or bottom-right corner of resource and...
- **Tokens (front matter):** `{spacing.xxs}` (2px) · `{spacing.xs}` (4px) · `{spacing.sm}` (8px) · `{spacing.md}` (12px) · `{spacing.lg}` (16px) · `{spacing.xl}` (24px) · `{spacing.xxl}`...
- **Universal section rhythm:** every page in the set uses `{spacing.section}` (64px) as the vertical gap between major content blocks. Card grids use `{spacing.xl}` (24px) gutters;...

## Do & Avoid
- Reserve `{colors.primary}` for primary CTAs, active states, decorative corner squares, and this system wordmark itself. Treat it as a precious resource.
- Stack hero/footer chapters in `{colors.surface-dark}` and body sections in `{colors.canvas}` — alternate them in a predictable rhythm down the page.
- Anchor a `{component.corner-this system}` to one corner of every reusable card. It is the system's identity tag.
- Use `{rounded.sm}` (2px) on every interactive element. Never go to 0, never go past 4.
- Build hierarchy from font weight (400 vs 700) and size, not from color tinting. Body text stays `{colors.ink}` or `{colors.body}` regardless of context.
