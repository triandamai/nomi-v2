# Taste Card: Aubergine Team Messaging
- **Category:** Productivity & SaaS | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter Tight, Inter
- **Best For:** team chat apps, enterprise collaboration hubs, clear channel navigation and warm accents

An inspired interpretation of Slacc's design language — a workplace messaging brand built on a deep aubergine primary, with cream-lavender hero gradients, blue inline links, and pill CTAs. The system pairs a proprietary humanist sans for display with a...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #ffffff;
  --taste-surface-2: #592466;
  --taste-ink: #1d1d1d;
  --taste-line: #e6e6e6;
  --taste-accent: #4a154b;
  --taste-accent-ink: #ffffff;
  --taste-accent-hover: #3860be;
  --taste-success: #007a5a;
  --taste-danger: #cc4117;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 90px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 58px / w600 / lh 1.25 / ls -0.464px
- **display-lg:** `Inter Tight` — 50px / w700 / lh 1.12 / ls -0.6px
- **caption:** `Inter` — 14px / w400 / lh 1.43 / ls 0.1px
- **display-xxl:** `Inter Tight` — 64px / w700 / lh 1.12 / ls -0.768px
- **display-md:** `Inter Tight` — 32px / w700 / lh 1.25 / ls -0.256px
- **heading-lg:** `Inter Tight` — 24px / w700 / lh 1.33 / ls -0.096px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `2px`, sm: `4px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `48px`.
- **Base unit**: 8px (with 4 / 12 / 16 / 20 / 24 / 28 sub-tokens for fine vertical rhythm).
- **Tokens**: `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 20px · `{spacing.xxl}` 24px · `{spacing.huge}` 28px.
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-md}`, padding `14px 28px`, rounded `{rounded.pill}` 90px.
- Pressed state `button-primary-pill-pressed` shifts background to `{colors.primary-press}`.

## Do & Avoid
- Reserve `{colors.primary}` aubergine for filled CTAs, the featured pricing tier, and the closing aubergine band — it's the brand's chromatic monotheism.
- Use `{rounded.pill}` (90px) for every button across the system — never a rounded-rectangle button.
- Pair display tiers with negative letter-spacing (`-0.768px` at 64px); the proprietary face needs the tracking pull.
- Compose hero bands with pastel-mesh gradient backdrop + floating product UI mockup; the gradient is the depth.
- Use `{colors.link-blue}` for inline links — it's the only chromatic departure from aubergine and is part of the brand voice.
