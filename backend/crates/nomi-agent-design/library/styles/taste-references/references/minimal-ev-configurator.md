# Taste Card: Minimal EV Configurator
- **Category:** Enterprise & Automotive | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** electric vehicle & hardware configurators, radical subtraction and full-viewport photography

This system website is an exercise in radical subtraction — a digital showroom where the product is everything and the interface is almost nothing. The page opens with a full-viewport hero that fills the entire screen with cinematic car photography: three...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #ffffff;
  --taste-ink-muted: #8e8e8e;
  --taste-accent: #3e6ae1;
  --taste-light-ash: #f4f4f4;
  --taste-carbon-dark: #171a20;
  --taste-graphite: #393c41;
  --taste-pewter: #5c5e62;
  --taste-cloud-gray: #eeeeee;
  --taste-pale-silver: #d0d1d2;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **Hero Title:** `Inter` — 500 / w48px (1.20) / lh normal
- **Product Name:** `Inter` — 500 / w20px (1.18) / lh normal
- **Nav Item:** `Inter` — 500 / w16.8px (1.20) / lh normal
- **Body Text:** `Inter` — 400 / w20px (1.43) / lh normal
- **Button Label:** `Inter` — 500 / w16.8px (1.20) / lh normal
- **Sub-link:** `Inter` — 400 / w20px (1.43) / lh normal

## Shapes, Elevation & Component Signature
- clean surfaces, glows, or atmospheric effects on UI elements
- The hero imagery itself provides all visual richness — sunset skies, reflected light on car surfaces, ground shadows from studio lighting
- **Common values**: 8px (0.5rem), 16px (1rem), 21.44px (1.34rem)
- **Button padding**: 4px (minimal outer) with content centering via flexbox, 4px 16px for nav items
- Default: bg `#3E6AE1` (Electric Blue), text `#FFFFFF`, fontSize 14px, fontWeight 500, padding 4px with inner content centering, borderRadius 4px, minHeight 40px, width 200px

## Do & Avoid
- Let photography dominate every screen — the product IS the design
- Use Electric Blue (`#3E6AE1`) exclusively for primary CTAs — never for decorative purposes
- Maintain viewport-height sections for major content blocks — one message per screen
- Keep typography at weight 400-500 only — no bold, no light, no extremes
- Use 4px border-radius for all interactive elements — precision over playfulness
