# Taste Card: Warm Neutral Enterprise DB
- **Category:** Cloud & Data Infra | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter, Newsreader
- **Best For:** enterprise cloud software, ERP consoles, warm neutral ladder with charcoal actions

An analysis of this design language — an enterprise system built on a warm neutral ladder rather than a colour palette. Six numbered greys carry almost every surface, a single dark charcoal carries every action, and the famous red is held back for the...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface-2: #f5f4f2;
  --taste-ink: #161513;
  --taste-line: #e4e1dd;
  --taste-accent: #312d2a;
  --taste-accent-ink: #ffffff;
  --taste-danger: #d63b25;
  --taste-primary-pressed: #47423e;
  --taste-brand-mark: #c74634;
  --taste-ink-deep: #211e1c;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `Inter` — 16px / w400 / lh 22.4px
- **caption:** `Inter` — 12px / w400 / lh 20px
- **display-serif-xl:** `Newsreader` — 56px / w400 / lh 67.2px
- **display-serif-lg:** `Newsreader` — 40px / w400 / lh 48px
- **display-serif-md:** `Newsreader` — 36px / w400 / lh 43.2px
- **display-sans-lg:** `Inter` — 40px / w300 / lh 52px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `15px`.
- **Base unit**: 8px, though the working steps are finer at the small end and jump hard at the large end.
- **Tokens**: `{spacing.xs}` 10px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 18px · `{spacing.xl}` 20px · `{spacing.xxl}` 24px · `{spacing.xxxl}` 32px ·...
- Background `{colors.canvas}`, text `{colors.ink}`, type `{typography.body}`, rounded `{rounded.none}`, 85px tall
- Full width and identical on every page. Carries a hamburger, the wordmark, a wide search field and three utility icons

## Do & Avoid
- Build page structure from the neutral ladder. Moving a section one rung is the system's way of saying "new region".
- Keep `{colors.brand-mark}` on the wordmark and nowhere else. Its scarcity is what gives it weight.
- Run every action through `{colors.primary}` at `{rounded.xs}` with `10px 16px` padding, whatever the context.
- Flip polarity rather than changing colour when an action lands on a dark band — use `{components.button-primary-inverse}`.
- Hold `{spacing.section}` at 48px on every full-width band; the uniform rhythm is what makes the small tonal steps legible.
