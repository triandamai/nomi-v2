# Taste Card: Velvet Dark Inbox
- **Category:** Developer Tools & IDEs | **Archetype:** dark-technical | **Mode:** light | **Fonts:** Inter
- **Best For:** keyboard-first email clients, executive productivity apps, luxury dark chrome

An inspired interpretation of Superhumon's design language — a fast-email productivity brand split between an editorial dark hero (deep indigo navy with violet-sky atmospheric backdrop and a portrait subject) and a quiet white content body with...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #c9b4fa;
  --taste-ink: #292827;
  --taste-line: #e8e4dd;
  --taste-accent: #1b1938;
  --taste-accent-ink: #ffffff;
  --taste-primary-deep: #0e0c1f;
  --taste-ink-mute: #73706d;
  --taste-ink-faint: #9a9794;
  --taste-canvas-soft: #fafaf8;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 48px / w460 / lh 0.96 / ls -1.32px
- **display-lg:** `Inter` — 28px / w540 / lh 1.14 / ls -0.63px
- **caption:** `Inter` — 14px / w460 / lh 1.4
- **display-xxl:** `Inter` — 64px / w540 / lh 0.96
- **display-md:** `Inter` — 22px / w460 / lh 1.1 / ls -0.315px
- **heading-lg:** `Inter` — 20px / w460 / lh 1.2 / ls -0.4px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, full: `9999px`.
- **Base unit**: 8px (with 2 / 4 / 12 sub-tokens for fine work).
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.huge}` 64px.
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-md}`, padding `{spacing.md} {spacing.xl}` (12px 20px), rounded `{rounded.md}` 8px.
- Pressed state `button-primary-dark-pressed` shifts to `{colors.primary-deep}`.

## Do & Avoid
- Pair every hero with the violet-sky atmospheric backdrop and a half-bleed portrait subject when possible.
- Render display tiers at sub-default weights (460 / 540) — the warmth is the typographic signature.
- Use rounded-rectangle CTAs at 8px radius everywhere except the hero (where pill-shaped is the rule).
- Close every marketing page with a deep-teal CTA band.
- Use warm dark grey `{colors.ink}` for body text — never pure black.
