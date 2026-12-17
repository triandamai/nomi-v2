# Taste Card: Sky Halo Assistant
- **Category:** AI & Agents | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Inter
- **Best For:** consumer AI assistants, floating prompt bars, clean off-white workspace shells

An analysis of this design language — a signed-out AI chat shell on warm off-white, where a white left rail, one floating white prompt pill and a soft sky-blue glow carry the whole page, every control is a fully rounded pill, the only fill color is a pale...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #faf9f9;
  --taste-surface: #ffffff;
  --taste-ink: #0b57d0;
  --taste-ink-muted: #444746;
  --taste-accent: #9dd2ff;
  --taste-accent-ink: #000000;
  --taste-glow: #c2e2fd;
  --taste-surface-chip: #f2f0f0;
  --taste-tone-1: #1f1f1f;
  --taste-ink-icon: #727676;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 28px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 36px / w320 / lh 44px
- **card-title:** `Inter` — 15px / w540 / lh 20px
- **body:** `Inter` — 15px / w400 / lh 20px
- **button:** `Inter` — 14px / w500 / lh 20px
- **heading:** `Inter` — 28px / w350 / lh 36px
- **body-lg:** `Inter` — 17px / w400 / lh 24px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `20px`, md: `28px`, lg: `32px`, xl: `40px`, full: `9999px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 0 12px, 36px tall, about 69px wide. No border or shadow; it sits right of "Get...
- Otherwise identical to `button-sign-in-top`: `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 0 12px, 36px tall, but stretched to...

## Do & Avoid
- Keep the white `nav-rail` and the `{colors.canvas}` main area on every page; the frame is the product.
- Use `{colors.primary}` only for the main action pill (`button-sign-in-top`, `button-download`) and always pair it with the black `{colors.on-primary}` label.
- Put secondary pills like `button-get-app-top` in `{colors.surface-chip}`, never in an outline.
- Set every control in `{rounded.full}` and every content card in `{rounded.md}` or `{rounded.xl}`.
- Reserve `{colors.link}` for text: `button-text-link` and the location name.
