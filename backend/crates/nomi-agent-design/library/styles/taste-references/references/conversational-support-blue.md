# Taste Card: Conversational Support Blue
- **Category:** Productivity & SaaS | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Plus Jakarta Sans
- **Best For:** customer support desks, inbox helpdesks, friendly conversational SaaS

An editorial customer-service marketing canvas built around a soft cream-white ground, charcoal type set in Plus Jakarta Sans (this system proprietary geometric sans), and a single confident Fin Orange (#ff5600) reserved for the Fin AI brand. Cards live as...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f5f1ec;
  --taste-surface: #ffffff;
  --taste-surface-2: #ebe7e1;
  --taste-ink: #111111;
  --taste-ink-muted: #626260;
  --taste-line: #d3cec6;
  --taste-accent: #111111;
  --taste-accent-ink: #ffffff;
  --taste-success: #0bdf50;
  --taste-danger: #c41c1c;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Plus Jakarta Sans` — 72px / w500 / lh 1.05 / ls -2.0px
- **display-lg:** `Plus Jakarta Sans` — 56px / w500 / lh 1.10 / ls -1.4px
- **headline:** `Plus Jakarta Sans` — 28px / w500 / lh 1.20 / ls -0.5px
- **card-title:** `Plus Jakarta Sans` — 22px / w500 / lh 1.25 / ls -0.3px
- **body:** `Plus Jakarta Sans` — 16px / w400 / lh 1.50
- **button:** `Plus Jakarta Sans` — 15px / w500 / lh 1.20

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `24px`.
- **Product UI mockups** dominate every section's right column or center band — these are screenshots, not illustrations.
- **No atmospheric gradients, no spotlight cards, no pastel section blocks.** The cream + white system is deliberately restrained.
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px ·...
- Card interior padding: `{spacing.lg}` 24px on pricing/feature cards; `{spacing.xl}` 32px on testimonial/discount cards; `{spacing.xxl}` 48px on CTA banners.

## Do & Avoid
- Reserve `{colors.canvas}` cream as the system's anchor surface — never replace with pure white.
- Lift cards from cream onto white (`{colors.surface-1}`) for hierarchy.
- Use **`button-fin`** Fin Orange ONLY on Fin AI product CTAs and Fin badges.
- Pair Plus Jakarta Sans display at weight 500 with body at 400.
- Use product UI screenshots as the protagonist of every section.
