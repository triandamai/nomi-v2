# Taste Card: Emerald Postgres Studio
- **Category:** Cloud & Data Infra | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Plus Jakarta Sans
- **Best For:** backend-as-a-service consoles, Postgres studio dashboards, dark neutral with emerald accent

An inspired interpretation of Supabaze's design language — an open-source database platform built on a clean white-and-near-black system with a single signature emerald-green CTA, a custom humanist sans display tier, and dense product UI mockups composited...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #171717;
  --taste-ink-muted: #212121;
  --taste-line: #dfdfdf;
  --taste-accent: #3ecf8e;
  --taste-accent-ink: #171717;
  --taste-primary-deep: #24b47e;
  --taste-primary-soft: #4ade80;
  --taste-ink-mute: #707070;
  --taste-ink-mute-2: #9a9a9a;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Plus Jakarta Sans` — 48px / w500 / lh 1.1 / ls -1.44px
- **display-lg:** `Plus Jakarta Sans` — 36px / w500 / lh 1.15 / ls -0.72px
- **caption:** `Plus Jakarta Sans` — 13px / w400 / lh 1.45
- **display-xxl:** `Plus Jakarta Sans` — 64px / w500 / lh 1.1 / ls -1.92px
- **display-md:** `Plus Jakarta Sans` — 28px / w500 / lh 1.2 / ls -0.42px
- **heading-lg:** `Plus Jakarta Sans` — 22px / w500 / lh 1.2

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, full: `9999px`.
- **Base unit**: 8px (with 2 / 4 / 12 sub-tokens for fine work).
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.huge}` 64px.
- Background `{colors.primary}`, text `{colors.on-primary}` (near-black, NOT white), type `{typography.button-md}`, padding `{spacing.sm} {spacing.lg}` (8px 16px), rounded `{rounded.sm}` 6px.
- Pressed state `button-primary-green-pressed` shifts to `{colors.primary-deep}`.

## Do & Avoid
- Reserve `{colors.primary}` emerald for filled CTAs and the wordmark accent — it should appear sparingly.
- Render display tiers at weight 500 with negative letter-spacing — the engineered tightness is part of the brand.
- Use `{rounded.sm}` 6px for buttons — this system-ish radii, never pill-shaped.
- Composite product UI mockups inside `{rounded.lg}` containers with subtle Level 2 shadows.
- Use near-black `{colors.ink}` on the emerald button (not white) — the green reads as "lit" with dark type, which is the brand's idiosyncratic choice.
