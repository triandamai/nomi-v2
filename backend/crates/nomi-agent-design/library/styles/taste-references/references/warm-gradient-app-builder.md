# Taste Card: Warm Gradient App Builder
- **Category:** Developer Tools & IDEs | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Inter
- **Best For:** no-code and AI app builders, approachable startup launches, soft atmospheric heroes

This system website radiates warmth through restraint. The entire page sits on a creamy, parchment-toned background (`#f7f4ed`) that immediately separates it from the cold-white conventions of most developer tool sites. This isn't minimalism for...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f7f4ed;
  --taste-surface: #f7f4ed;
  --taste-ink: #fcfbf8;
  --taste-ink-muted: #5f5f5d;
  --taste-accent: #3b82f6;
  --taste-charcoal: #1c1c1c;
  --taste-light-cream: #eceae4;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **Display Hero:** `Inter` — 60px (3.75rem) / w600 / lh 1.00–1.10 (tight)
- **Display Alt:** `Inter` — 60px (3.75rem) / w480 / lh 1.00 (tight)
- **Section Heading:** `Inter` — 48px (3.00rem) / w600 / lh 1.00 (tight)
- **Sub-heading:** `Inter` — 36px (2.25rem) / w600 / lh 1.10 (tight)
- **Card Title:** `Inter` — 20px (1.25rem) / w400 / lh 1.25 (tight)
- **Body Large:** `Inter` — 18px (1.13rem) / w400 / lh 1.38

## Shapes, Elevation & Component Signature
- Hero: soft, warm multi-color gradient wash (pinks, oranges, blues) behind hero — atmospheric, barely visible
- Footer: gradient background with warm tones transitioning to the bottom
- Scale: 8px, 10px, 12px, 16px, 24px, 32px, 40px, 56px, 80px, 96px, 128px, 176px, 192px, 208px
- The scale expands generously at the top end — sections use 80px–208px vertical spacing for editorial breathing room
- Shadow: `rgba(0,0,0,0) 0px 0px 0px 0px, rgba(0,0,0,0) 0px 0px 0px 0px, rgba(255,255,255,0.2) 0px 0.5px 0px 0px inset, rgba(0,0,0,0.2) 0px 0px 0px 0.5px inset, rgba(0,0,0,0.05) 0px 1px...

## Do & Avoid
- Use the warm cream background (`#f7f4ed`) as the page foundation — it's the brand's signature warmth
- Use Camera Plain Variable at display sizes with negative letter-spacing (-0.9px to -1.5px)
- Derive all grays from `#1c1c1c` at varying opacity levels for tonal unity
- Use the inset shadow technique on dark buttons for tactile depth
- Use `#eceae4` borders instead of shadows for card containment
