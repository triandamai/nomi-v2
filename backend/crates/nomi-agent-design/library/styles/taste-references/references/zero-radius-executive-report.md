# Taste Card: Zero-Radius Executive Report
- **Category:** Enterprise & Automotive | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Inter
- **Best For:** management consulting, research publications, oversized light headlines and sharp 0px corners

An analysis of this system & Company's design language — a flagship consulting brand built on a stark editorial foundation of light-weight oversized Sans headlines, full-bleed photography, and razor-sharp zero-radius chrome, anchored by an electric-blue...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #ffffff;
  --taste-surface-2: #d9e8fc;
  --taste-ink: #000000;
  --taste-ink-muted: #666666;
  --taste-line: #e6e6e6;
  --taste-accent: #2251ff;
  --taste-accent-ink: #ffffff;
  --taste-accent-hover: #f1f3fd;
  --taste-danger: #d51f31;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 92px / w300 / lh 96px
- **display:** `Inter` — 64px / w300 / lh 76.8px
- **body:** `Inter` — 16px / w300 / lh 24px
- **button:** `Inter` — 18px / w400 / lh 24px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **display-md:** `Inter` — 44px / w300 / lh 52px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `8px`, lg: `10px`, xl: `20px`.
- **Base unit**: 8px (0.5rem).
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 16px · `{spacing.md}` 24px · `{spacing.lg}` 32px · `{spacing.xl}` 40px · `{spacing.xxl}` 48px ·...
- A white `{colors.surface}` bar with the "this system & Company" wordmark, the primary menu in `{typography.body}` `{colors.ink}`, a search affordance, and "Sign in / Subscribe"....
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button}`, padding `8px 24px`, rounded `{rounded.none}`. Disabled state in `button-primary-disabled`...

## Do & Avoid
- Reserve `{colors.primary}` (electric blue) for action — CTAs, links, active accents — never as a decorative fill.
- Set large display headlines in Sans at weight 300 (`{typography.display}`) — thin type at monumental scale is the brand voice.
- Keep all chrome razor-sharp at `{rounded.none}` — buttons, inputs, cards, and image frames are zero-radius rectangles.
- Use the black circular `button-icon-radial` (`{rounded.full}`) as the recurring "continue / explore" punctuation.
- Anchor dark moments with `{colors.deep-blue}` (#051C2C) bands — subscribe strip, footer, full-bleed editorial cards.
