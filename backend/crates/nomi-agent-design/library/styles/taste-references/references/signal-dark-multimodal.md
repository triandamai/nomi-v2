# Taste Card: Signal Dark Multimodal
- **Category:** AI & Agents | **Archetype:** dark-technical | **Mode:** light | **Fonts:** DM Sans
- **Best For:** multimodal AI labs, high-contrast dark launches, audio-video generation portals

This system presents itself as a premium AI infrastructure brand through a striking duality — bold black-pill CTAs and stark white canvas for marketing, paired with vibrant gradient product cards (orange-red, magenta-pink, purple, blue) that turn each...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f8fa;
  --taste-ink: #0a0a0a;
  --taste-ink-muted: #45515e;
  --taste-line: #e5e7eb;
  --taste-accent: #0a0a0a;
  --taste-accent-ink: #ffffff;
  --taste-success: #e8ffea;
  --taste-primary-soft: #181e25;
  --taste-brand-coral: #ff5530;
  --taste-sans: 'DM Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `DM Sans` — 56px / w600 / lh 1.10 / ls -1.5px
- **card-title:** `DM Sans` — 20px / w600 / lh 1.40
- **caption:** `DM Sans` — 13px / w400 / lh 1.70
- **hero-display:** `DM Sans` — 80px / w600 / lh 1.10 / ls -2px
- **heading-lg:** `DM Sans` — 40px / w600 / lh 1.20 / ls -1px
- **heading-md:** `DM Sans` — 32px / w600 / lh 1.25 / ls -0.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `20px`.
- The vibrant gradient product cards carry their own atmospheric depth via internal radial gradients and silhouette imagery — no shadow needed; the color does the work.
- Brand-tinted shadows (`rgba(44, 30, 116, 0.16) 0px 0px 15px`) appear under purple-themed cards for subtle ambient lift.
- **Base unit**: 4px (8px primary increment).
- **Tokens**: `{spacing.xxs}` (4px) · `{spacing.xs}` (8px) · `{spacing.sm}` (12px) · `{spacing.md}` (16px) · `{spacing.lg}` (20px) · `{spacing.xl}` (24px) · `{spacing.xxl}` (32px) ·...

## Do & Avoid
- Use `{colors.primary}` (black) as the dominant CTA — it's the brand's most recognizable interactive element.
- Reserve product brand colors (`{colors.brand-coral}`, `{colors.brand-magenta}`, `{colors.brand-blue}`, `{colors.brand-purple}`) ONLY for product-identity moments — never for general...
- Pair `{rounded.hero}` (32px) gradient cards with `{rounded.xl}` (16px) white cards in the same viewport — the radius contrast is the visual signature.
- Apply `{rounded.full}` to every button, every pill tab, every badge.
- Use `{typography.hero-display}` (80px) with -2px letter-spacing for hero displays — never compromise the leading or letter-spacing.
