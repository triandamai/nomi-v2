# Taste Card: Warm Cream Payment Rail
- **Category:** Fintech & Commerce | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** global payment networks, card-issuer marketing, warm cream canvas and orbital pill shapes

This system experience reads like a warm, editorial magazine built from soft stone and signal orange. The canvas is a muted putty-cream (`#F3F0EE`) — not white, not gray, but a color that feels like the paper of a premium annual report. On top of that...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f3f0ee;
  --taste-ink: #141413;
  --taste-ink-muted: #696969;
  --taste-accent: #eb001b;
  --taste-accent-yellow: #f79e1b;
  --taste-signal-orange: #cf4500;
  --taste-light-signal-orange: #f37338;
  --taste-clay-brown: #9a3a0a;
  --taste-lifted-cream: #fcfbfa;
  --taste-white: #ffffff;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **H1 (hero):** `Inter` — 500 / w64px / lh -1.28px (-2%)
- **H2 (section):** `Inter` — 500 / w44px / lh -0.72px (-2%)
- **H3 (card title):** `Inter` — 500 / w28.8px (1.2) / lh -0.48px (-2%)
- **H4 (subhead):** `Inter` — 700 / w18.2px (1.3) / lh normal
- **Eyebrow (H5):** `Inter` — 700 / w14px / lh 0.56px (+4%)
- **Body paragraph:** `Inter` — 450 / w22.4px (1.4) / lh normal

## Shapes, Elevation & Component Signature
- **Orbital arcs** (Light Signal Orange, ~1px): trace connective paths across sections
- **this system watermark headlines**: cream-on-cream text gives sections an almost-pressed-paper quality
- **Base unit**: 8px (confirmed by dembrandt extraction and computed styles)
- **Scale**: 8 / 16 / 24 / 32 / 48 / 64 / 96 / 128 (powers of 8)
- Background: Ink Black (`#141413`)

## Do & Avoid
- Use Canvas Cream (`#F3F0EE`) as the default body background — never pure white
- Mask service/feature imagery as perfect circles, not rectangles or rounded rectangles
- Attach a white satellite CTA to the bottom-right of each circular portrait
- Set headlines in MarkForMC weight 500 with -2% letter-spacing
- Use weight 450 (not 400) for body paragraphs
