# Taste Card: Ice Blue Agent Graph
- **Category:** AI & Agents | **Archetype:** dark-technical | **Mode:** hybrid | **Fonts:** Inter, JetBrains Mono
- **Best For:** agent orchestration tools, developer observability, monospaced dark technical portals

An analysis of this design language — a near-black engineering site lit in pale ice blue, where ultra-light TWK Lausanne headlines meet a monospaced Aeonik Mono voice for every button, link and label, dark bands alternate with an ice-white product canvas,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #030710;
  --taste-surface: #0d1322;
  --taste-ink: #ffffff;
  --taste-ink-muted: #161f34;
  --taste-line: #99d3ff;
  --taste-accent: #e5f4ff;
  --taste-accent-ink: #030710;
  --taste-sky: #7fc8ff;
  --taste-azure: #006ddd;
  --taste-canvas-alt: #05070b;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 13.5px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 81px / w200 / lh 89.1px / ls -2.43px
- **body:** `Inter` — 18px / w300 / lh 25.2px
- **button:** `JetBrains Mono` — 15.75px / w400 / lh 15.75px
- **stat:** `Inter` — 90px / w300 / lh 99px / ls -2.7px
- **heading-xl:** `Inter` — 72px / w300 / lh 79.2px / ls -2.16px
- **heading-lg:** `Inter` — 63px / w300 / lh 69.3px / ls -1.89px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `6.75px`, sm: `8px`, md: `13.5px`, lg: `18px`, xl: `31.5px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.xs}`, padding 13.5px 27px, 54px tall, no border or shadow.
- Transparent on `{colors.canvas}`, `{colors.ink}` label in `{typography.button}`, 1px `{colors.hairline-steel}` border, `{rounded.xs}`, padding 13.5px 27px, 54px tall.

## Do & Avoid
- Keep dark bands on `{colors.canvas}` and light bands on `{colors.canvas-light}`, alternating rather than mixing grey tones between them.
- Use `button-primary` on dark and `button-ink` on light; pair each with its outlined partner (`button-this system-dark` or `button-outline-light`).
- Set every headline in TWK Lausanne at 300 or lighter with negative tracking; let `{typography.display}` drop to 200.
- Write all controls, links and small labels in Aeonik Mono via `{typography.button}` and `{typography.mono-label}`.
- Frame light-band cards with the 1px `{colors.stroke-sky}` gradient, as on `pricing-tier` and `use-case-card`.
