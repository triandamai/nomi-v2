# Taste Card: Forest Document Database
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** Plus Jakarta Sans
- **Best For:** managed databases, developer documentation, deep forest-green technical surfaces

This system carries a strong dual-mode visual identity — dark deep-teal hero bands with bright accent green ({colors.brand-green}) CTAs paired with stark white documentation surfaces. The signature green pill button is unmistakable across product, pricing,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fff8e0;
  --taste-surface: #f9fbfa;
  --taste-ink: #f06bb8;
  --taste-ink-muted: #3d4f5b;
  --taste-line: #e1e5e8;
  --taste-accent: #00ed64;
  --taste-accent-ink: #001e2b;
  --taste-warning: #946f3f;
  --taste-primary-deep: #00b545;
  --taste-primary-pressed: #008c34;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Plus Jakarta Sans` — 56px / w500 / lh 1.15 / ls -1px
- **heading-1:** `Plus Jakarta Sans` — 48px / w500 / lh 1.20 / ls -0.5px
- **heading-2:** `Plus Jakarta Sans` — 36px / w500 / lh 1.25 / ls -0.5px
- **caption:** `Plus Jakarta Sans` — 13px / w400 / lh 1.40
- **hero-display:** `Plus Jakarta Sans` — 72px / w500 / lh 1.10 / ls -1.5px
- **heading-3:** `Plus Jakarta Sans` — 28px / w500 / lh 1.30

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `24px`.
- Dark teal hero bands carry atmospheric gradient depth
- Code mockup cards on hero use canvas-dark surface with terminal aesthetic
- **Base unit**: 4px (8px primary increment)
- **Tokens**: `{spacing.xxs}` (4px) through `{spacing.hero}` (120px)

## Do & Avoid
- Use `{colors.brand-green}` (bright accent green) for primary CTAs everywhere
- Pair dark-teal hero bands with bright green CTA pills
- Apply `{rounded.full}` to every button, every status badge
- Apply `{rounded.lg}` (12px) to cards consistently
- Use category accent colors (purple, orange, green, teal) ONLY for course tags
