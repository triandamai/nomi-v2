# Taste Card: Warm Amber Frontier Lab
- **Category:** AI & Agents | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Newsreader, Inter
- **Best For:** European AI labs, crisp geometric marketing, open-weight API documentation

This system AI brands itself with a singular signature — atmospheric sunset gradients (mustard, orange, deep red) layered over photography of mountains, plus a horizontal "sunset this system" bar that closes every page. The system pairs warm cream-yellow...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fff8e0;
  --taste-surface: #fafafa;
  --taste-surface-2: #3d3d3d;
  --taste-ink: #1f1f1f;
  --taste-ink-muted: #4a4a4a;
  --taste-line: #e5e5e5;
  --taste-accent: #fa520f;
  --taste-accent-ink: #ffffff;
  --taste-primary-deep: #cc3a05;
  --taste-sunshine-300: #ffd06a;
  --taste-sans: 'Newsreader', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Newsreader` — 64px / w400 / lh 1.10 / ls -1px
- **heading-1:** `Newsreader` — 52px / w400 / lh 1.15 / ls -0.5px
- **heading-2:** `Inter` — 36px / w500 / lh 1.20 / ls -0.5px
- **caption:** `Inter` — 13px / w400 / lh 1.40
- **hero-display:** `Newsreader` — 84px / w400 / lh 1.05 / ls -1.5px
- **heading-3:** `Inter` — 28px / w500 / lh 1.25

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `20px`.
- The atmospheric depth on this system hero comes from the photographic mountain-sunset imagery — natural light gradient does the work
- The "sunset this system" closing band carries depth via its multi-stop gradient (red → orange → yellow → cream)
- **Base unit**: 4px (8px primary increment)
- **Tokens**: `{spacing.xxs}` (4px) · `{spacing.xs}` (8px) · `{spacing.sm}` (12px) · `{spacing.md}` (16px) · `{spacing.lg}` (20px) · `{spacing.xl}` (24px) · `{spacing.xxl}` (32px) ·...

## Do & Avoid
- Reserve `{colors.primary}` (saturated orange) for primary CTAs and active states only
- Use the **sunset this system band** at the foot of every page — it's the brand's most recognizable signature
- Pair PP Editorial Old (display) with Inter (UI) — never substitute either with a generic alternative
- Apply `{rounded.md}` (8px) to buttons and `{rounded.lg}` (12px) to cards consistently
- Use cream-yellow surfaces ({colors.cream}) for form panels, feature cards, and footer
