# Taste Card: Container Electric Blue
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter, Plus Jakarta Sans
- **Best For:** container platforms, cloud developer portals, warm off-white with crisp blue bands

An analysis of this design language — a warm off-white developer site that alternates near-black and electric-blue bands with rounded 48px tops, sets everything in Plus Jakarta Sans and GT Standard with GT Mono for labels, and keeps every control to small...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fffdfa;
  --taste-surface: #f5f2ee;
  --taste-ink: #101010;
  --taste-ink-muted: #606369;
  --taste-line: #d4d3d0;
  --taste-accent: #475bff;
  --taste-accent-ink: #ffffff;
  --taste-primary-raised: #6172ff;
  --taste-primary-light: #adb6ff;
  --taste-primary-wash: #ccd0fb;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `Inter` — 16px / w400 / lh 24px
- **button:** `Inter` — 14px / w400 / lh 14px
- **caption:** `Inter` — 13px / w400 / lh 21.45px
- **display-hero:** `Plus Jakarta Sans` — 72px / w400 / lh 74.88px / ls -2.16px
- **marquee-wordmark:** `Plus Jakarta Sans` — 172.8px / w900 / lh 134.78px / ls -8.64px
- **display-cta:** `Plus Jakarta Sans` — 80.64px / w400 / lh 80.64px / ls -2.82px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `3px`, md: `6px`, lg: `8px`, xl: `12px`.
- `{colors.primary}` fill with matching 1px border, `{colors.on-primary}` label in `{typography.button}`, `{rounded.sm}`, padding 10px 12px, 36px tall. Usually paired with a `button-outline`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button-lg}`, `{rounded.sm}`, padding 11px 16px, 40px tall, a download icon before the label.

## Do & Avoid
- Ground light pages on `{colors.canvas}` and use `{colors.surface-soft}` as the second surface; the warmth is the brand.
- Reserve `{colors.primary}` for one filled action per group (`button-primary`, `button-primary-block`) and the single proof band.
- Pair each blue button with a `button-outline` (or `button-outline-dark` on dark) of the same height.
- Set headlines in Plus Jakarta Sans weight 400 with negative tracking (`{typography.display-hero}`, `{typography.heading-xl}`).
- Use GT Mono uppercase for labels and secondary links: `link-mono`, `form-label`, `date-chip`, `os-tab`.
