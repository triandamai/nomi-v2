# Taste Card: Coral Hospitality Stays
- **Category:** Retail & Hospitality | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Inter
- **Best For:** hospitality booking, travel marketplaces, rental listings, warm coral CTA and photo-first cards

A warm, generous consumer marketplace anchored on a clean white canvas and this system Rausch (#ff385c), the single brand voltage that carries every primary CTA, search-button orb, and rating dot. Type runs Plus Jakarta Sans VF at modest weights — display...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f7;
  --taste-ink: #222222;
  --taste-ink-muted: #6a6a6a;
  --taste-line: #dddddd;
  --taste-accent: #ff385c;
  --taste-accent-ink: #ffffff;
  --taste-accent-hover: #b32505;
  --taste-danger: #c13515;
  --taste-primary-active: #e00b41;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 14px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 28px / w700 / lh 1.43
- **display-lg:** `Inter` — 22px / w500 / lh 1.18 / ls -0.44px
- **caption:** `Inter` — 14px / w500 / lh 1.29
- **display-md:** `Inter` — 21px / w700 / lh 1.43
- **display-sm:** `Inter` — 20px / w600 / lh 1.20 / ls -0.18px
- **title-md:** `Inter` — 16px / w600 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `14px`, lg: `20px`, xl: `32px`.
- **Flat (no shadow):** Body, hero, footer, all editorial bands — 95% of surfaces.
- **Card hover float:** `box-shadow: rgba(0, 0, 0, 0.02) 0 0 0 1px, rgba(0, 0, 0, 0.04) 0 2px 6px 0, rgba(0, 0, 0, 0.1) 0 4px 8px 0` — applied to property cards on pointer hover, the...
- **Base unit:** 4px (with 2px micro-step).
- **Tokens:** `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.base}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px...

## Do & Avoid
- Keep accent color surgical on primary CTAs and active indicators rather than tinting every card or panel.
- Maintain crisp neutral surface separation (hairlines or step-shifted elevation) and WCAG AA text contrast.
