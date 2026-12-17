# Taste Card: Spruce Green Finance Guide
- **Category:** Fintech & Commerce | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter, Inter Tight
- **Best For:** personal finance comparison, loan/card calculators, deep spruce green with crisp tables

An analysis of this design language — a personal-finance comparison platform built almost entirely from one deep green and a ladder of mints beneath it. Editorial pages open on a green gradient band, then drop to near-white where dense comparison tables do...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #e8fdac;
  --taste-ink: #000000;
  --taste-ink-muted: #64666a;
  --taste-line: #ebebec;
  --taste-accent: #008254;
  --taste-accent-ink: #ffffff;
  --taste-danger: #de2828;
  --taste-primary-deep: #006642;
  --taste-forest: #00482f;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 52px / w700 / lh 1.15
- **display-lg:** `Inter Tight` — 40px / w700 / lh 1.2
- **heading-1:** `Inter Tight` — 36px / w700 / lh 1.2
- **heading-2:** `Inter` — 28px / w700 / lh 1.25
- **caption:** `Inter` — 12px / w500 / lh 1.4
- **heading-3:** `Inter Tight` — 20px / w700 / lh 1.3

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xxs: `1px`, xs: `2px`, sm: `4px`, md: `6px`, lg: `8px`.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 20px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.section}`...
- `{spacing.md}` is the universal control padding — both `{button-primary}` and `{button-secondary}` use a flat 16px on all sides, which is what gives the buttons their this system, chunky...
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.ui-label}`, rounded `{rounded.xs}`, padding `{spacing.md}`, Elevation Level 3.
- Uppercase label. The flat 16px padding on all four sides is what gives it its blocky proportion, and the 2px radius keeps it reading as a rectangle rather than a pill.

## Do & Avoid
- Spend `{colors.primary}` on actions and active states only — buttons, rating stars, active tabs, in-body links.
- Reach for the mint ladder (`{colors.mint-50}` → `{colors.mint-200}`) when a section needs separation; it is the system's substitute for elevation.
- Keep controls at `{rounded.xs}` and cards at `{rounded.lg}`; save `{rounded.xxxl}` for decorative panels and photo frames.
- Separate table rows with a single `{colors.hairline}` rule and no vertical dividers.
- Use the lime family for emphasis that has to survive on a green ground, where `{colors.primary}` would disappear.
