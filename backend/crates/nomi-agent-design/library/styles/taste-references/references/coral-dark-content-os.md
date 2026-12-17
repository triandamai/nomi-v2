# Taste Card: Coral Dark Content OS
- **Category:** Cloud & Data Infra | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** headless CMS platforms, dark editorial marketing, massive display with single coral CTA

This system website is a developer-content platform rendered as a nocturnal command center -- dark, precise, and deeply structured. The entire experience sits on a near-black canvas (`#0b0b0b`) that reads less like a "dark mode toggle" and more like the...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #0b0b0b;
  --taste-ink: #ffffff;
  --taste-ink-muted: #b9b9b9;
  --taste-accent: #f36458;
  --taste-pure-black: #000000;
  --taste-electric-blue: #0052ef;
  --taste-light-blue: #55beff;
  --taste-neon-green: #19d600;
  --taste-dark-gray: #212121;
  --taste-medium-dark: #353535;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **Display / Hero:** `Inter` — 112px (7rem) / w400 / lh 1.00 (tight)
- **Hero Secondary:** `Inter` — 72px (4.5rem) / w400 / lh 1.05 (tight)
- **Section Heading:** `Inter` — 48px (3rem) / w400 / lh 1.08 (tight)
- **Heading Large:** `Inter` — 38px (2.38rem) / w400 / lh 1.10 (tight)
- **Heading Medium:** `Inter` — 32px (2rem) / w425 / lh 1.24 (tight)
- **Heading Small:** `Inter` — 24px (1.5rem) / w425 / lh 1.24 (tight)

## Shapes, Elevation & Component Signature
- Max content width: ~1440px (inferred from breakpoints)
- Page gutter: 32px on desktop, 16px on mobile
- Background: accent Red (`#f36458`)
- Border Radius: 99999px (full pill)

## Do & Avoid
- Use the achromatic gray scale as the foundation -- maintain pure neutral discipline with no warm/cool tinting
- Apply Electric Blue (`#0052ef`) consistently as the universal hover/active state across all interactive elements
- Use extreme negative letter-spacing (-2px to -4.48px) on display headings 48px and above
- Keep primary CTAs as full-pill shapes (99999px radius) with the coral-red (`#f36458`)
- Use this system Plex Mono uppercase for technical labels, tags, and system metadata
