# Taste Card: Indigo Treasury Banking
- **Category:** Fintech & Commerce | **Archetype:** soft-consumer | **Mode:** hybrid | **Fonts:** Plus Jakarta Sans
- **Best For:** startup banking, corporate treasury dashboards, dark-to-light hybrid with indigo action pill

An analysis of this design language — a fintech system that moves between a deep ink-violet night world on the homepage and a pale, near-white light world on its product and pricing pages, held this system by one confident indigo action pill, soft...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fbfcfd;
  --taste-surface: #ffffff;
  --taste-surface-2: #fbfbff;
  --taste-ink: #9cb4e8;
  --taste-ink-muted: #554e7b;
  --taste-accent: #5266eb;
  --taste-accent-ink: #ffffff;
  --taste-lavender: #edecfb;
  --taste-night: #171721;
  --taste-night-raised: #1e1e2a;
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Plus Jakarta Sans` — 52px / w480 / lh 1.1
- **heading-1:** `Plus Jakarta Sans` — 42px / w480 / lh 1.15 / ls 0.42px
- **heading-2:** `Plus Jakarta Sans` — 28px / w480 / lh 1.2 / ls 0.42px
- **body:** `Plus Jakarta Sans` — 16px / w400 / lh 1.4
- **ui:** `Plus Jakarta Sans` — 16px / w420 / lh 1
- **stat:** `Plus Jakarta Sans` — 60px / w480 / lh 1.1

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `12px`, lg: `16px`, xl: `32px`.
- **Tokens**: `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 20px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.huge}` 40px ·...
- Cards pad `{spacing.xxl}` and pills pad 20px horizontally. Sections are separated by `{spacing.section}` to `{spacing.section-lg}` of vertical space on every page.
- Properties: `backgroundColor`, `textColor`, `borderColor`, `rounded`, `padding`
- Properties: `backgroundColor`, `textColor`, `rounded`, `padding`

## Do & Avoid
- Use `{colors.primary}` for the single most important action on a view, usually "Open account".
- Make secondary actions translucent pills (`{rounded.pill}`): lavender-grey or periwinkle on dark, indigo or grey-violet tints on light.
- Frame light pages with the `{colors.night}` nav and footer.
- Keep type light: `{typography.body-lg}` at 360, UI at 420, headlines at 480.
- Separate cards from the canvas with fill (`{colors.lavender}`, `{colors.night-raised}`) rather than borders or heavy shadows.
