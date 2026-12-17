# Taste Card: Earth Green Coffee Retail
- **Category:** Retail & Hospitality | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Inter
- **Best For:** coffee shops, cafe loyalty apps, F&B ordering menus, earth-green palette on warm cream

This system' design system is a **warm, confident retail flagship** wearing the green of their storefront apron across every surface. The canvas alternates between a neutral-warm cream (`#f2f0eb`) and a ceramic off-white (`#edebe9`) — colors that reference...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ink: #ffffff;
  --taste-accent: #006241;
  --taste-green-accent: #00754a;
  --taste-house-green: #1e3932;
  --taste-green-uplift: #2b5148;
  --taste-green-light: #d4e9e2;
  --taste-gold: #cba258;
  --taste-gold-light: #dfc49d;
  --taste-gold-lightest: #faf6ee;
  --taste-neutral-cool: #f9f9f9;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **Display (text-10):** `Inter` — 400–600 / w1.2 / lh -0.16px
- **Jumbo (text-9):** `Inter` — 400–600 / w1.2 / lh -0.16px
- **Hero Large (text-8):** `Inter` — 400–600 / w1.2–1.5 / lh -0.16px
- **H1:** `Inter` — 600 / w36px / lh -0.16px
- **H2:** `Inter` — 400 / w36px / lh -0.16px
- **Body Large:** `Inter` — 400–600 / w33.25px (~1.75) / lh -0.16px

## Shapes, Elevation & Component Signature
- **No gradient system** — surfaces are solid color-block
- **Color-block banding** carries perceived depth (dark-green bands read as "recessed feature zones" between cream/white body sections)
- `--outerGutter: 1.6rem` (16px, default / mobile)
- `--outerGutterMedium: 2.4rem` (24px, tablet)
- Background: `#00754A` (Green Accent)

## Do & Avoid
- Use Neutral Warm (`#f2f0eb`) or Ceramic (`#edebe9`) as page canvas instead of pure white — the warm cream is the signature
- Map the green tiers to their intended surface role — accent Green for headings, Green Accent for CTAs, House Green for deep bands, Uplift for decorative
- Keep tracking tight at `-0.01em` / `-0.16px` on Plus Jakarta Sans across the whole system
- Use 50px full-pill radius on every button without exception
- Apply `transform: scale(0.95)` as the universal button active state
