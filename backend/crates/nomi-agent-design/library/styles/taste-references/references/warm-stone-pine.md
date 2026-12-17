# Taste Card: Warm Stone & Pine

- **Archetype:** soft-consumer | **Mode:** light | **Density:** airy | **Vibe:** calm European consumer fintech with warm alabaster surfaces, deep pine ink, and crisp rectangular actions
- **Best For:** digital insurance, personal finance, consumer subscription apps, healthcare/wellness onboarding, trust-led comparison pages

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f9f7f6;
  --taste-surface-alt: #f0ecea;
  --taste-ink: #00140f;
  --taste-ink-muted: #9a9795;
  --taste-ink-soft: #4f4c4a;
  --taste-line: #ddd8d5;
  --taste-accent: #f2ffc9;
  --taste-hover: #1a2c27;
  --taste-sans: 'Inter', system-ui, sans-serif;
  --taste-radius: 4px;
  --taste-radius-card: 20px;
  --taste-radius-modal: 24px;
  --taste-radius-pill: 9999px;
  --taste-shadow-float: 0 2px 40px 0 rgba(0, 0, 0, 0.10);
  --taste-ease: ease;
}
```

## 5 Numeric Craft Rules
1. **Two-tone display stack:** Set hero and section headlines in `Inter 600` at `40px/1.20` (`-0.01em`), pairing line 1 in `#00140f` directly with line 2 in `#9a9795` at the exact same weight and size.
2. **Flat tonal card separation:** Use `#f9f7f6` cards (`20px` radius, `0` shadow, `0` border) directly on `#ffffff` ground so depth comes from warm tone rather than elevation.
3. **Sharp-soft radius tension:** Pair crisp `4px`-radius rectangular `#00140f` buttons against `20px`–`24px` cards and `9999px` circular controls and micro pills.
4. **Strict lime-cream accent budget:** Restrict `#f2ffc9` to tiny `12px` semibold status pills (`NEW`, `Essential`) straddling card top edges (`-12px` offset) or inside the `#00140f` top ribbon — under 2% of total page area.
5. **Restrained kinetic cadence:** Limit motion to `0.2s ease` colour/border snaps on controls, `0.4s ease` chevron rotations on `1px #ddd8d5` FAQ rows, and `30s linear infinite` monochrome press marquees.

## Typography & Open-License Swaps
- **Primary & only family:** `Inter` (`400` body/lists, `500` nav/stats, `600` display/cards/buttons). Open-license on Google Fonts — no swap needed.
- **Scale:** H1 `40px/1.20` (`-0.01em`), H2 `32px/1.20` (`-0.01em`), H3 `24px/1.20`, Card Title `20px/1.20`, Body `16px/1.50`, Sub-label `14px/1.50`, Micro pill `12px/1.50`.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Anchor the viewport with a full-bleed `#00140f` announcement strip (`42px` tall) holding a `#f2ffc9` `NEW` pill and white `14px` semibold copy.
2. Follow with an uncluttered `#ffffff` nav bar and a split hero: left column (~55%) stacks a two-tone `40px` `#00140f`/`#9a9795` headline, three `20px` solid `#00140f` check-circle bullets, and a crisp `4px`-radius `#00140f` CTA; right column (~45%) seats a clean mobile UI frame inside a `#f9f7f6` `24px`-radius pedestal.
3. Below the fold, align a 3-column horizontal shelf of `#f9f7f6` `20px`-radius product cards topped with centered straddling `#f2ffc9` badges and monochrome minimalist object illustrations.

## Avoid
- Drop shadows or borders on standard content cards (reserve `0 2px 40px rgba(0,0,0,0.1)` strictly for floating modals/overlays).
- Pill-shaped primary CTA buttons (breaks the crisp `4px` fintech precision).
- Saturated gradients, loud neon accents, pure `#000000` ink, or heavy `700`–`800` display weights.
