# Taste Card: Teal Ink Answer Engine
- **Category:** AI & Agents | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter, Newsreader
- **Best For:** search engines, citation-first research UI, calm off-white knowledge workspaces

An analysis of this design language — a near-white answer engine run from a quiet left rail, where a deep teal-navy ink replaces black, translucent ink tints draw every hairline and tonal fill, a single graphite fill marks the committed action, a teal...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fbfbfb;
  --taste-surface: #ffffff;
  --taste-surface-2: #dbeaea;
  --taste-ink: #0b2833;
  --taste-ink-muted: #475d65;
  --taste-line: #d7dbdd;
  --taste-accent: #252525;
  --taste-accent-ink: #fbfbfb;
  --taste-success: #016b1d;
  --taste-danger: #a23544;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `Inter` — 16px / w400 / lh 24px
- **ui:** `Inter` — 14px / w400 / lh 20px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **display-hero:** `Newsreader` — 48px / w400 / lh 48px
- **heading-section:** `Newsreader` — 36px / w400 / lh 40px
- **heading-faq:** `Newsreader` — 36px / w300 / lh 43.2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button-lg}`, `{rounded.lg}`, padding 0 24px, 56px tall, no shadow. `button-outline` sits 12px to its right.
- `{colors.canvas}` fill with a 1px `{colors.hairline}` border, `{colors.ink}` label in `{typography.button-lg}`, `{rounded.lg}`, padding 0 24px, 56px tall; same size as `button-primary`...

## Do & Avoid
- Set all text in `{colors.ink}` and derive muted levels from it (`{colors.ink-muted}`, `{colors.ink-subtle}`), never from neutral grey.
- Reserve `{colors.primary}` for the one committed action in a view: `button-primary`, `button-plan`, `button-auth`, `domain-tab-active`.
- Use tonal fills (`button-tonal-sm`, `button-auth-tonal`, `filter-pill-active`) for secondary actions instead of a second color.
- Draw every boundary with `{colors.hairline}` or `{colors.hairline-soft}` at 1px; let white cards on `{colors.canvas}` supply the depth.
- Keep `{colors.accent}` small: `badge-new`, `badge-popular`, trend labels and highlighted perks only.
