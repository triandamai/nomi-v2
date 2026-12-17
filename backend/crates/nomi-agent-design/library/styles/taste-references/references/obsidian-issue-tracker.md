# Taste Card: Obsidian Issue Tracker
- **Category:** Productivity & SaaS | **Archetype:** dark-technical | **Mode:** hybrid | **Fonts:** Inter
- **Best For:** engineering issue trackers, dark SaaS dashboards, crisp charcoal panels and single indigo focus

A near-black product-focused marketing canvas built around #010102 (the deepest dark surface of any tool in this collection), light gray text (#f7f8f8), and the signature lavender-blue (#5e6ad2) used as the single chromatic accent. The system reads as...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #010102;
  --taste-surface: #0f1011;
  --taste-surface-2: #141516;
  --taste-ink: #f7f8f8;
  --taste-ink-muted: #d0d6e0;
  --taste-line: #23252a;
  --taste-accent: #5e6ad2;
  --taste-accent-ink: #ffffff;
  --taste-accent-hover: #828fff;
  --taste-success: #27a644;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 80px / w600 / lh 1.05 / ls -3.0px
- **display-lg:** `Inter` — 56px / w600 / lh 1.10 / ls -1.8px
- **headline:** `Inter` — 28px / w600 / lh 1.20 / ls -0.6px
- **card-title:** `Inter` — 22px / w500 / lh 1.25 / ls -0.4px
- **body:** `Inter` — 16px / w400 / lh 1.50 / ls -0.05px
- **button:** `Inter` — 14px / w500 / lh 1.20

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `24px`.
- **Product UI screenshots** dominate as decorative depth.
- **No atmospheric gradients, no spotlight cards.**
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px ·...
- Card interior padding: `{spacing.lg}` 24px on feature/pricing cards; `{spacing.xl}` 32px on testimonial cards; `{spacing.xxl}` 48px on CTA banners.

## Do & Avoid
- Reserve `{colors.canvas}` (#010102) as the system's anchor surface — the faint blue tint is intentional.
- Use `{colors.primary}` lavender ONLY for: brand mark, primary CTA, focus ring, link emphasis.
- Use the four-step surface ladder for hierarchy. Avoid skipping levels.
- Pair display weight 600 with body weight 400 — this system resists 700+ display weights.
- Apply negative letter-spacing aggressively on display.
