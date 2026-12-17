# Taste Card: Midnight Indigo Gallery
- **Category:** AI & Agents | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** DM Sans, JetBrains Mono
- **Best For:** generative image galleries, creative AI showcases, monospace art platforms

An analysis of this design language — a two-faced system: a midnight-indigo landing page set in JetBrains Mono under a warped ASCII-art wordmark, with color-coded glass pill buttons, and a near-white app shell in DM Sans where a single vermilion splash...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #06051d;
  --taste-surface: #314062;
  --taste-surface-2: #feebe7;
  --taste-ink: #ffffff;
  --taste-ink-muted: #cad5e2;
  --taste-line: #232438;
  --taste-accent: #f2330d;
  --taste-primary-wash: #fbecea;
  --taste-pill-sky: #0f1c36;
  --taste-pill-plum: #281730;
  --taste-sans: 'DM Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **button:** `DM Sans` — 16px / w500 / lh 24px
- **section-heading:** `JetBrains Mono` — 30px / w400 / lh 37.5px
- **body-mono:** `JetBrains Mono` — 16px / w400 / lh 26px
- **caption-mono:** `JetBrains Mono` — 14px / w400 / lh 22.75px
- **code:** `JetBrains Mono` — 12px / w400 / lh 20.57px
- **page-title:** `DM Sans` — 48px / w800 / lh 72px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `6px`, lg: `8px`, xl: `12px`.
- `{colors.pill-sky}` fill, `{colors.label-mint}` label in `{typography.button}`, `{rounded.full}`, padding 8px 20px, 42px tall, 1px `{colors.hairline}` outline, emerald person-plus icon...
- `{colors.pill-plum}` fill, `{colors.label-cream}` label in `{typography.button}`, `{rounded.full}`, padding 8px 20px, 42px tall, 1px `{colors.hairline}` outline and a...

## Do & Avoid
- Make every action a `{rounded.full}` pill, on both the dark landing and the light app.
- Give each landing action its own hue: a dark tinted fill such as `{colors.pill-sky}`, a bright matching icon and a pale label like `{colors.label-mint}`.
- Outline dark pills, `hero-tray` and `project-tile` with the 1px `{colors.hairline}` instead of a shadow.
- Set landing headings and body in JetBrains Mono at weight 400, separated by size and `{colors.ink}` against `{colors.ink-muted}`.
- Keep the app shell grey and let `{colors.primary}` appear only on the active route, the active segment, `button-sidebar-signup` and links.
