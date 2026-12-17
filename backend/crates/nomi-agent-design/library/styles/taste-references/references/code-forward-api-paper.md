# Taste Card: Code-Forward API Paper
- **Category:** AI & Agents | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Inter
- **Best For:** ML API catalogs, interactive playground cards, white code-first developer portals

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f9f7f3;
  --taste-surface: #f3f0e8;
  --taste-ink: #202020;
  --taste-line: #202020;
  --taste-accent: #ea2804;
  --taste-accent-ink: #ffffff;
  --taste-success: #2b9a66;
  --taste-primary-deep: #c01f00;
  --taste-body: #3a3a3a;
  --taste-charcoal: #575757;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 10px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 72px / w700 / lh 1.0 / ls -1.8px
- **display-lg:** `Inter` — 48px / w700 / lh 1.0 / ls -1px
- **caption:** `Inter` — 12px / w400 / lh 1.33
- **display-xxl:** `Inter` — 128px / w700 / lh 1.0 / ls -3px
- **display-md:** `Inter` — 30px / w600 / lh 1.2 / ls -0.5px
- **heading-lg:** `Inter` — 38.4px / w600 / lh 0.83 / ls -0.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `10px`, lg: `16px`, full: `9999px`.
- **Hero atmospheric mesh** — the orange-to-pink gradient backing the home hero is a layered radial mesh: `{colors.primary}` core → `{colors.hero-glow}` mid-stop → `{colors.hero-pink}`...
- **Code-story dark band** — the "How it works" section uses `{colors.surface-dark}` full-bleed with a single hairline `{colors.divider-dark}` separating narrative copy and code well.
- **Base unit**: 4px, with the working scale on multiples of 4 / 8 / 16.
- **Tokens**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.xxxl}` 48px...

## Do & Avoid
- Use `{colors.canvas}` (cream) as the default page background. White (`{colors.surface-card}`) appears only on individual cards, inputs, and the hero illustration backdrop.
- Reserve `{colors.primary}` for the primary CTA, the home hero band, and inline links — three roles, nothing else.
- Set every interactive element to `{rounded.full}` — buttons, inputs, badges, avatars, pills.
- Step content cards up to `{rounded.md}` (10px) or `{rounded.lg}` (16px) — never sharp corners.
- Open hero bands with `{typography.display-xxl}` (128px) and `{typography.display-xl}` (72px) at `lineHeight: 1.0` with negative letter-spacing.
