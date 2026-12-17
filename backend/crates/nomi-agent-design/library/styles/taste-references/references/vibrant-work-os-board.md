# Taste Card: Vibrant Work OS Board
- **Category:** Productivity & SaaS | **Archetype:** bento-product | **Mode:** light | **Fonts:** Poppins
- **Best For:** team work management, kanban/table SaaS boards, bold display with multi-status chips

An inspired interpretation of this reference's design language — a bright, status-driven Work OS aesthetic that pairs heavy Poppins display type and tight negative tracking with an electric-indigo primary CTA, a multi-status accent palette (working orange,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #ffffff;
  --taste-surface-2: #dbdbff;
  --taste-ink: #fcd0f8;
  --taste-line: #dddfeb;
  --taste-accent: #6161ff;
  --taste-accent-ink: #ffffff;
  --taste-danger: #ff7575;
  --taste-primary-pressed: #5555df;
  --taste-primary-deep: #595ad4;
  --taste-sans: 'Poppins', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Poppins` — 64px / w600 / lh 1.2 / ls -1.28px
- **display-lg:** `Poppins` — 56px / w600 / lh 1.2 / ls -1.12px
- **caption:** `Poppins` — 13px / w300 / lh 1.4 / ls -0.195px
- **display-md:** `Poppins` — 48px / w500 / lh 1.2 / ls -0.96px
- **heading-lg:** `Poppins` — 36px / w600 / lh 1.3 / ls -0.72px
- **heading-md:** `Poppins` — 32px / w500 / lh 1.3 / ls -0.64px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0`, xs: `3px`, sm: `4px`, md: `6px`, lg: `8px`, xl: `12px`.
- **Tokens (front matter)**: `{spacing.hairline}` 2 · `{spacing.xxxs}` 4 · `{spacing.xxs}` 6 · `{spacing.xs}` 8 · `{spacing.sm}` 12 · `{spacing.md}` 16 · `{spacing.lg}` 20 · `{spacing.xl}`...
- Card interior padding is `{spacing.xl}` for default feature cards, `{spacing.xxxl}` for hero / inverted-ink panels.
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-md}`, padding `8px 16px`, rounded `{rounded.pill}`.
- Pressed state lives in `button-primary-pressed` (background `{colors.primary-pressed}`).

## Do & Avoid
- Reserve `{colors.primary}` for primary actions and the in-product active indicator — never for decoration.
- Render every primary CTA as a `{rounded.pill}` pill — flat-rectangle CTAs break the brand's signature shape.
- Use Poppins with negative tracking at every display step; let `-1.28px` on `{typography.display-xl}` carry the brand voice.
- Place product screenshots inside `{rounded.xxxl}` cards with the diffuse blue-tinted `{components.feature-card-elevated}` shadow.
- Cycle long pages through the body-color rhythm: white → pastel callout → dark-ink panel → white.
