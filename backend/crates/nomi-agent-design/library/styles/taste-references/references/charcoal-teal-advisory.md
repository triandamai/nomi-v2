# Taste Card: Charcoal Teal Advisory
- **Category:** Enterprise & Automotive | **Archetype:** bento-product | **Mode:** light | **Fonts:** Open Sans
- **Best For:** consulting & advisory portals, B2B executive reports, charcoal navigation with crisp teal accent

An inspired interpretation of this design language — a conservative global-consultancy system built on charcoal navigation, photographic hero scrims, an Open Sans single-family typographic ladder, and a single decisive teal-blue accent used for every CTA,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #0076a8;
  --taste-line: #d0d0ce;
  --taste-accent: #007cb0;
  --taste-accent-ink: #ffffff;
  --taste-danger: #d23939;
  --taste-tone-1: #000000;
  --taste-ink-charcoal: #53565a;
  --taste-hairline-soft: #ededed;
  --taste-divider-strong: #707070;
  --taste-sans: 'Open Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 100px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Open Sans` — 40px / w700 / lh 1.15
- **display-lg:** `Open Sans` — 36px / w700 / lh 1.18
- **caption:** `Open Sans` — 12px / w300 / lh 1.4
- **display-md:** `Open Sans` — 32px / w700 / lh 1.22
- **display-sm:** `Open Sans` — 28px / w700 / lh 1.25
- **heading-lg:** `Open Sans` — 24px / w700 / lh 1.3

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, hairline: `1px`, xs: `8px`, sm: `10px`, full: `100px`, circle: `9999px`.
- Photographic hero scrims — full-bleed images carry a 30 – 50 % charcoal overlay to keep `{colors.scrim-text}` legible.
- Multi-color collage illustrations (orange + green + blue cubes) anchor the top-right of homepage and survey heroes — these are art assets, not chrome.
- **Tokens**: `{spacing.hairline}` 1 px · `{spacing.xxs}` 4 px · `{spacing.xs}` 8 px · `{spacing.sm}` 12 px · `{spacing.md}` 16 px · `{spacing.lg}` 24 px · `{spacing.xl}` 32 px ·...
- Section vertical padding alternates: photographic hero bands use `{spacing.section-lg}` (96 px); white content bands use `{spacing.section}` (64 px).

## Do & Avoid
- Reserve `{colors.primary}` teal for every CTA, text link, and divider — its repetition is the brand's most consistent signal.
- End every page with `{components.footer-multicol}` on a `{colors.footer-ground}` ground; the slim `{components.legal-fineprint-band}` closes underneath.
- Set body copy in Open Sans Light (300) — the editorial weight is part of the brand voice.
- Use `{components.hero-photographic}` (full-bleed photo + charcoal scrim) for every page entry; the dark scrim is what keeps `{colors.scrim-text}` legible.
- Use `{rounded.full}` only on `{components.button-primary}` / `{components.button-outline}` — this system corners everywhere else.
