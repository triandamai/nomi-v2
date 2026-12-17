# Taste Card: Sleek Dark Neobank
- **Category:** Fintech & Commerce | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** mobile neobanks, multi-currency wallets, sleek dark cards and precision tabular balances

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f4f4f4;
  --taste-ink: #191c1f;
  --taste-line: #e2e2e7;
  --taste-accent: #494fdf;
  --taste-accent-ink: #ffffff;
  --taste-warning: #ec7e00;
  --taste-danger: #e23b4a;
  --taste-primary-bright: #4f55f1;
  --taste-primary-deep: #3a40c4;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 80px / w500 / lh 1.0 / ls -0.8px
- **display-lg:** `Inter` — 48px / w500 / lh 1.21 / ls -0.48px
- **caption:** `Inter` — 13px / w400 / lh 1.4
- **display-xxl:** `Inter` — 136px / w500 / lh 1.0 / ls -2.72px
- **display-md:** `Inter` — 40px / w500 / lh 1.2 / ls -0.4px
- **heading-lg:** `Inter` — 32px / w500 / lh 1.19 / ls -0.32px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `8px`, md: `12px`, lg: `20px`, xl: `28px`, full: `9999px`.
- **Product mockup hero bands** — the home page features a phone mockup full-bleed against `{colors.canvas-dark}`, with the device's own glow providing the only atmospheric depth. No...
- **Featured plan card** — the cobalt-violet `{component.plan-card-featured}` sits inside the otherwise dark planning grid as a single saturated colour block, marking the recommended tier...
- **Base unit**: 4px, with the working scale on multiples of 4 / 8 / 16.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 6px · `{spacing.sm}` 8px · `{spacing.md}` 14px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.xxxl}` 48px...

## Do & Avoid
- Switch full bands between `{colors.canvas-dark}` (storytelling) and `{colors.canvas-light}` (catalogue). The two-mode rhythm is core.
- Use `{component.button-primary}` (white pill on dark) as the primary CTA on every dark hero band. It's the brand's loudest action.
- Reserve `{colors.primary}` for the featured plan card and the brand wordmark — the cobalt should feel like a deliberate stamp, not a colour theme.
- Set hero headlines in **Aeonik Pro 500** at 80–136px with `lineHeight: 1.0` and large negative letter-spacing.
- Use **Inter** for body, button labels, captions — never substitute Aeonik Pro for body type.
