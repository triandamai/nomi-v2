# Taste Card: Urban Monochrome Mobility
- **Category:** Media & Consumer | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Inter
- **Best For:** ride-hailing, delivery & logistics apps, bold black-and-white contrast and clear map/booking controls

An inspired interpretation of this design language — a transportation-and-delivery super-app brand whose web surface is a black-and-white duet, framed by a custom geometric display sans, accented by a single signature pill shape (radius 999px) on every...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #e2e2e2;
  --taste-ink: #000000;
  --taste-line: #4b4b4b;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-body: #5e5e5e;
  --taste-mute: #afafaf;
  --taste-canvas-soft: #efefef;
  --taste-canvas-softer: #f3f3f3;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 36px / w700 / lh 44px
- **display-lg:** `Inter` — 32px / w700 / lh 40px
- **caption:** `Inter` — 12px / w400 / lh 20px
- **display-xxl:** `Inter` — 52px / w700 / lh 64px
- **display-md:** `Inter` — 24px / w700 / lh 32px
- **display-sm:** `Inter` — 20px / w700 / lh 28px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, md: `8px`, lg: `12px`, xl: `16px`, pill: `999px`, pill-tab: `36px`.
- **Black bands as polarity-flip depth**: the brand uses pure black `{colors.primary}` mid-page bands to break the white-on-white rhythm. The polarity shift IS the depth cue.
- **Editorial illustrations as in-card depth**: every promo card has a single 4:3 illustration as its left or right column. The illustration's visual weight is part of the card's elevation...
- **Base unit**: 4 px. Most captured values are multiples of 4 with a few 6-px sub-multiples (10, 14) inside button padding.
- **Tokens**: `{spacing.xxs}` 4 px · `{spacing.xs}` 6 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 20 px · `{spacing.2xl}` 24 px ·...

## Do & Avoid
- Reserve `{colors.primary}` (`#000000`) for every primary CTA pill. One black pill per visible viewport is the brand's whole conversion story.
- Use `{rounded.pill}` 999 px on every interactive element (buttons, chips, app pills). The pill IS the brand's geometric signature.
- Render cards in `{rounded.xl}` 16 px — promo cards, content cards, the ride-request form card, the annual-showcase card all share this radius.
- Set every headline in `{typography.display-*}` weight 700 in sentence-case. The display face never carries body copy.
- Use polarity-flipped black promo bands mid-page to break up white-on-white rhythm. The polarity shift IS the depth cue.
