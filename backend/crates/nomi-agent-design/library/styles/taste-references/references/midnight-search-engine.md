# Taste Card: Midnight Search Engine
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** Sora, Inter
- **Best For:** search APIs, enterprise discovery SaaS, midnight-navy sections with electric blue CTA

An analysis of this design language — a midnight-navy enterprise SaaS system that alternates deep #000033 bands with pale grey content sections, sets every headline in tightly tracked Sora, and spends its electric-blue gradient only on filled calls to action.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f6f6f6;
  --taste-surface: #3a70ff;
  --taste-surface-2: #9698c3;
  --taste-ink: #76a0ff;
  --taste-ink-muted: #484c7a;
  --taste-line: #242757;
  --taste-accent: #1e59ff;
  --taste-accent-ink: #ffffff;
  --taste-danger: #bf0000;
  --taste-primary-light: #457aff;
  --taste-sans: 'Sora', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Sora` — 77px / w700 / lh 1.05 / ls -4px
- **card-title:** `Sora` — 21px / w600 / lh 1.33
- **body:** `Inter` — 16px / w400 / lh 1.5
- **button:** `Sora` — 16px / w600 / lh 1.5 / ls 0.32px
- **caption:** `Sora` — 13px / w400 / lh 1.6
- **display-md:** `Sora` — 56px / w700 / lh 1.2 / ls -2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `9px`, xl: `10px`.
- `{colors.primary}` gradient fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.md}`, padding 0 24px, 56px tall. The 220-degree this system from...
- Transparent over `{colors.midnight}`, 2px `{colors.on-primary}` border, `{colors.on-primary}` label in `{typography.button}`, `{rounded.md}`, padding 0 24px, 56px tall, level 1 blue glow.

## Do & Avoid
- Bracket pages with `{colors.midnight}`: `nav-bar-dark` on top, `footer` below.
- Use `button-primary` for the single most important action per band.
- Pair a filled CTA with `button-outline-dark` or `button-white`, never two gradients.
- Set headlines in Sora bold with the negative tracking of `{typography.display}` and `{typography.heading-md}`.
- Keep body copy in Inter `{colors.ink-muted}`, not pure black.
