# Taste Card: Monochrome Athletic Flagship
- **Category:** Retail & Hospitality | **Archetype:** bold-color | **Mode:** light | **Fonts:** Inter Tight, Inter
- **Best For:** sportswear e-commerce, sneaker drops, full-bleed editorial photography and monochrome chrome

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #111111;
  --taste-line: #cacacb;
  --taste-accent: #111111;
  --taste-accent-ink: #ffffff;
  --taste-success: #007d48;
  --taste-soft-cloud: #f5f5f5;
  --taste-charcoal: #39393b;
  --taste-ash: #4b4b4d;
  --taste-mute: #707072;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 24px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-campaign:** `Inter Tight` — 96px / w500 / lh 0.9
- **heading-xl:** `Inter Tight` — 32px / w500 / lh 1.2
- **heading-lg:** `Inter Tight` — 24px / w500 / lh 1.2
- **heading-md:** `Inter Tight` — 16px / w500 / lh 1.75
- **body-md:** `Inter` — 16px / w400 / lh 1.5
- **body-strong:** `Inter` — 16px / w500 / lh 1.5

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `18px`, md: `24px`, lg: `30px`, full: `9999px`.
- **Editorial campaign tiles** create depth via cinematic perspective — a runner on a trail, a model in a courtyard — with the Space Grotesk display headline overlaid in white or...
- **Product card photography** is shot on flat `{colors.soft-cloud}` to remove any background depth, so the product itself is the only thing with form on the page.
- **Tokens (front matter):** `{spacing.xxs}` (2px) · `{spacing.xs}` (4px) · `{spacing.sm}` (8px) · `{spacing.md}` (12px) · `{spacing.lg}` (18px) · `{spacing.xl}` (24px) · `{spacing.xxl}`...
- **Universal rhythm:** every page in the set uses `{spacing.section}` (48px) as the vertical gap between major content blocks (campaign hero → trending row → featured row → shop-by-sport...

## Do & Avoid
- Reserve `{typography.display-campaign}` exclusively for editorial campaign hero lockups — never use 96px Space Grotesk for section headers or product titles.
- Use `{component.button-primary}` (`{colors.ink}` pill) as the single primary action per viewport. Pair it at most with `{component.button-secondary}` (`{colors.soft-cloud}` pill) for a...
- Stage every product photograph on `{colors.soft-cloud}` — the gray is the system's "studio."
- Keep all CTAs pill-shaped at `{rounded.lg}` (30px). Never introduce this system or `{rounded.sm}` button.
- Use `{colors.sale}` only on price rows — never on backgrounds, badges, or chrome.
