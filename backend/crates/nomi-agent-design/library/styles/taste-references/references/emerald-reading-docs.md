# Taste Card: Emerald Reading Docs
- **Category:** Productivity & SaaS | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** API documentation sites, developer guides, clean reading-first green-accented layouts

This system presents documentation infrastructure with a dual-mode aesthetic — atmospheric sky-gradient marketing heroes (cloud illustration backdrops, soft cream-to-blue washes) paired with dense developer-grade documentation surfaces. The system uses...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f7;
  --taste-ink: #0a0a0a;
  --taste-ink-muted: #3a3a3c;
  --taste-line: #e5e5e5;
  --taste-accent: #0a0a0a;
  --taste-accent-ink: #ffffff;
  --taste-danger: #d45656;
  --taste-brand-green: #00d4a4;
  --taste-brand-green-deep: #00b48a;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter` — 56px / w600 / lh 1.10 / ls -1.5px
- **heading-1:** `Inter` — 48px / w600 / lh 1.10 / ls -1px
- **heading-2:** `Inter` — 36px / w600 / lh 1.20 / ls -0.5px
- **caption:** `Inter` — 13px / w400 / lh 1.40
- **hero-display:** `Inter` — 72px / w600 / lh 1.05 / ls -2px
- **heading-3:** `Inter` — 28px / w600 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `24px`.
- The homepage hero uses an atmospheric photographic backdrop (cloud illustration on sky-gradient) for depth — no shadow needed; the imagery does the work
- The startups hero uses a similar treatment with a rocket-launch illustration cutting across the dark teal gradient
- **Base unit**: 4px (8px primary increment)
- **Tokens**: `{spacing.xxs}` (4px) · `{spacing.xs}` (8px) · `{spacing.sm}` (12px) · `{spacing.md}` (16px) · `{spacing.lg}` (20px) · `{spacing.xl}` (24px) · `{spacing.xxl}` (32px) ·...

## Do & Avoid
- Reserve `{colors.brand-green}` (accent mint) for accent CTAs and active state indicators only — even one accent button per viewport carries weight
- Use `{colors.primary}` (black) as the dominant CTA on light backgrounds; switch to `button-on-dark` (white pill) on dark hero bands
- Apply `{rounded.full}` to every button and pill; never soften pill corners
- Pair Inter (UI prose) with this system Plex Mono (code) — never introduce a third typeface
- Use atmospheric gradient hero bands sparingly (only the homepage and startups page); keep deeper surfaces flat and dense
