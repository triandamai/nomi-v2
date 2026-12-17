# Taste Card: Neutral Scheduling Grid
- **Category:** Productivity & SaaS | **Archetype:** bento-product | **Mode:** light | **Fonts:** Space Grotesk, Inter
- **Best For:** booking and calendar apps, scheduling SaaS, crisp neutral developer-friendly UI

A clean, calendar-software-first interface anchored on white canvas with black primary CTAs and custom Space Grotesk display typography. The system reads as friendly modern SaaS — generous whitespace, soft-rounded cards (~12px), product UI fragments shown...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f8f9fa;
  --taste-ink: #111111;
  --taste-ink-muted: #6b7280;
  --taste-line: #e5e7eb;
  --taste-accent: #111111;
  --taste-accent-ink: #ffffff;
  --taste-success: #10b981;
  --taste-warning: #f59e0b;
  --taste-danger: #ef4444;
  --taste-sans: 'Space Grotesk', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Space Grotesk` — 64px / w600 / lh 1.05 / ls -2px
- **display-lg:** `Space Grotesk` — 48px / w600 / lh 1.1 / ls -1.5px
- **button:** `Inter` — 14px / w600 / lh 1
- **caption:** `Inter` — 13px / w500 / lh 1.4
- **display-md:** `Space Grotesk` — 36px / w600 / lh 1.15 / ls -1px
- **display-sm:** `Space Grotesk` — 28px / w600 / lh 1.2 / ls -0.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, pill: `9999px`.
- Calendar widgets and product UI fragments embedded inside marketing cards carry their own internal shadows from the product UI itself — these are not system tokens, they're product...
- Avatar circles in testimonial sections sometimes carry pastel fill colors (`{colors.badge-orange}`, `{colors.badge-pink}`, etc.) — adds a small chromatic flourish without breaking the...
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...
- **Section padding:** `{spacing.section}` (96px) — the universal vertical rhythm between editorial bands.

## Do & Avoid
- Reserve `{colors.primary}` (#111111) for primary CTAs and h1/h2 type. this reference's button is near-black, not blue.
- Use Space Grotesk for every display headline. Pair with Inter body. Never blur the boundary.
- Apply negative letter-spacing on display sizes (-0.5 to -2px). Space Grotesk without it reads as off-brand.
- Use `{component.feature-card}` (light gray) and `{component.product-mockup-card}` (white with chrome) deliberately — the gray cards signal "abstract feature claim", white cards signal...
- Embed real product UI fragments inside marketing cards. Don't paint marketing illustrations of the product when you can show the product itself.
