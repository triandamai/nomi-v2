# Taste Card: Nocturne Audio Stage
- **Category:** Media & Consumer | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** DM Sans
- **Best For:** music & podcast apps, dark media players, charcoal surfaces where artwork and green play CTA pop

web interface is a dark, immersive music player that wraps listeners in a near-black cocoon (`#121212`, `#181818`, `#1f1f1f`) where album art and content become the primary source of color. The design philosophy is "content-first darkness" — the UI recedes...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #121212;
  --taste-surface: #181818;
  --taste-surface-2: #1f1f1f;
  --taste-ink: #ffffff;
  --taste-ink-muted: #b3b3b3;
  --taste-line: #4d4d4d;
  --taste-accent: #1ed760;
  --taste-warning: #ffa42b;
  --taste-danger: #f3727f;
  --taste-near-white: #cbcbcb;
  --taste-sans: 'DM Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **Section Title:** `DM Sans` — 24px (1.50rem) / w700 / lh normal
- **Feature Heading:** `DM Sans` — 18px (1.13rem) / w600 / lh 1.30 (tight)
- **Body Bold:** `DM Sans` — 16px (1.00rem) / w700 / lh normal
- **Body:** `DM Sans` — 16px (1.00rem) / w400 / lh normal
- **Button Uppercase:** `DM Sans` — 14px (0.88rem) / w600–700 / lh 1.00 (tight)
- **Button:** `DM Sans` — 14px (0.88rem) / w700 / lh normal

## Shapes, Elevation & Component Signature
- Scale: 1px, 2px, 3px, 4px, 5px, 6px, 8px, 10px, 12px, 14px, 15px, 16px, 20px
- Sidebar (fixed) + main content area
- Text: `#ffffff` or `#b3b3b3`
- Radius: 9999px (full pill)

## Do & Avoid
- Use near-black backgrounds (`#121212`–`#1f1f1f`) — depth through shade variation
- Apply accent Green (`#1ed760`) only for play controls, active states, and primary CTAs
- Use pill shape (500px–9999px) for all buttons — circular (50%) for play controls
- Apply uppercase + wide letter-spacing (1.4px–2px) on button labels
- Keep typography compact (10px–24px range) — this is an app, not a magazine
