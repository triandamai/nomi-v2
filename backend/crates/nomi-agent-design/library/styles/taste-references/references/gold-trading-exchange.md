# Taste Card: Gold Trading Exchange
- **Category:** Fintech & Commerce | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** trading terminals, crypto/stock exchanges, dense dark orderbooks with gold signal CTA

A confident financial-platform interface anchored on a deep near-black canvas, where this system iconic yellow (#FCD535) carries every primary CTA, brand accent, and value-claim moment. Type runs this system custom BinanceNova / BinancePlex stack at modest...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #1e2329;
  --taste-ink: #181a20;
  --taste-ink-muted: #707a8a;
  --taste-line: #eaecef;
  --taste-accent: #fcd535;
  --taste-accent-ink: #181a20;
  --taste-primary-active: #f0b90b;
  --taste-primary-disabled: #3a3a1f;
  --taste-muted-strong: #929aa5;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter` — 48px / w700 / lh 1.1 / ls -0.5px
- **button:** `Inter` — 14px / w600 / lh 1
- **caption:** `Inter` — 12px / w500 / lh 1.4
- **hero-display:** `Inter` — 64px / w700 / lh 1.1 / ls -1px
- **display-md:** `Inter` — 40px / w600 / lh 1.15 / ls -0.3px
- **display-sm:** `Inter` — 32px / w600 / lh 1.2

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `2px`, sm: `4px`, md: `6px`, lg: `8px`, xl: `12px`, pill: `9999px`.
- **Yellow → dark vertical gradient backdrop** on the Futures Arena hero: `{colors.primary}` fading down to `{colors.canvas-dark}`. This is a single-page treatment used for product-launch...
- **Coin-stack illustrations** flanking large stat blocks (3D rendered crypto coins, trophy icons). These are illustrations, not tokens — treat as content rather than design system surface.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...
- **Section padding (vertical):** `{spacing.section}` (80px) — slightly tighter than airy marketing sites (96px) because this system pages mix marketing bands with dense product surfaces...

## Do & Avoid
- Reserve `{colors.primary}` (accent Yellow) for primary actions, brand-claim headlines, and the wordmark. Never use it for secondary or decorative purposes — yellow's scarcity is what...
- Keep `{component.button-primary}` (yellow with black text) as the universal primary CTA across both dark and light modes. The same button appears identically on `{colors.canvas-dark}`...
- Use `{component.button-trading-up}` (green) and `{component.button-trading-down}` (red) only for explicit Buy/Sell or Long/Short actions. Never use them for general "confirm" or "cancel"...
- Use BinancePlex for every number. Prices, volumes, percentages, stat counters — all BinancePlex. Mixing BinanceNova into a number ticker breaks the trading-platform character.
- Choose canvas mode by surface intent: dark for marketing / product showcase / trading dashboards; light for transactional dialogs (buy / deposit / withdraw / form submission).
