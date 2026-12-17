# Taste Card: Dense Error Telemetry
- **Category:** Cloud & Data Infra | **Archetype:** dark-technical | **Mode:** hybrid | **Fonts:** Inter, Inter Tight
- **Best For:** error monitoring dashboards, APM observability consoles, data-dense dark tables

An inspired interpretation of Sentri's design language — a developer-tools brand built on a deep purple-violet midnight canvas, electric lime accents, and a slightly subversive illustrated personality. The system pairs a custom display sans (chunky,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #1f1633;
  --taste-surface: #ffffff;
  --taste-ink: #1f1633;
  --taste-ink-muted: #bdb8c0;
  --taste-line: #362d59;
  --taste-accent: #150f23;
  --taste-accent-ink: #ffffff;
  --taste-accent-lime: #c2ef4e;
  --taste-accent-pink: #fa7faa;
  --taste-accent-violet: #6a5fc1;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **caption:** `Inter` — 14px / w400 / lh 1.43
- **display-hero:** `Inter Tight` — 88px / w700 / lh 1.2
- **display-large:** `Inter Tight` — 60px / w500 / lh 1.1
- **heading-xl:** `Inter` — 30px / w500 / lh 1.2
- **heading-lg:** `Inter` — 27px / w500 / lh 1.25
- **heading-md:** `Inter` — 24px / w500 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `10px`, xl: `12px`, xxl: `18px`.
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.section}` 96px
- **Section padding**: `{spacing.section}` 96px between major page bands on desktop, collapsing to `{spacing.xxl}` 32px–48px on mobile.
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-cap}` (uppercase, 14px / 700, 0.2px tracking), padding `{spacing.md} {spacing.lg}` (12px 16px),...
- Pressed state lives in `button-primary-pressed`: background flips to `{colors.surface-press-stronger}`, text to `{colors.ink-press}`. The button effectively swaps polarities on press.

## Do & Avoid
- Reserve `{colors.accent-lime}` for keyword-highlight chips inside display headlines and the footer squiggle divider — never use it as a button background, never as body text.
- Pair every `button-primary` with `{typography.button-cap}` in uppercase with 0.2px tracking — the cadence is part of the brand, not a stylistic option.
- Treat the dark canvas (`{colors.surface-canvas-dark}`) and light canvas (`{colors.surface-canvas-light}`) as two complete worlds — let one own marketing/feature pages and the other own...
- Use sticker mascots to break section boundaries — let them overlap, tilt, and float; constraining them inside cards drains their personality.
- Use `card-pricing-featured` (dark inverted tier) instead of an accent-bordered light tier for the featured pricing column.
