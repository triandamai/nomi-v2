# Taste Card: Flat Paper Global News
- **Category:** Media & Consumer | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Roboto
- **Best For:** news portals, journalism grids, dense readable headlines with warm amber and live-red badges

An analysis of this design language — a hard-news editorial system built on flat white paper and dense Roboto headline stacks, signed by one saturated orange used as logo block and section-eyebrow bar, punctuated by a live-red that marks breaking coverage...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #000000;
  --taste-ink-muted: #595959;
  --taste-line: #d8d8d8;
  --taste-accent: #fa9000;
  --taste-accent-ink: #ffffff;
  --taste-live-red: #c31833;
  --taste-charcoal: #333333;
  --taste-soft: #f0f0f0;
  --taste-silver: #bebebe;
  --taste-sans: 'Roboto', system-ui, -apple-system, sans-serif;
  --taste-radius: 10px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `Roboto` — 16px / w400 / lh 1.5
- **button:** `Roboto` — 16px / w400 / lh 1
- **caption:** `Roboto` — 12px / w400 / lh 1.4
- **headline-xl:** `Roboto` — 40px / w700 / lh 1.2
- **headline-lg:** `Roboto` — 32px / w700 / lh 1.25
- **headline-md:** `Roboto` — 24px / w700 / lh 1.3

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `2px`, sm: `4px`, md: `10px`, lg: `18px`, xl: `22px`, full: `9999px`.
- **Photo scrims**: leadership portrait cards fade to dark at the base so white names hold contrast.
- **Section rails**: the teal and crimson vertical bars read like broadcast side-straps, giving flat pages a stage-set depth.
- **Base unit**: 8px with tight 2/4px steps for chrome and metadata.
- **Tokens (front matter)**: `{spacing.xxs}` 2px · `{spacing.xs}` 4px · `{spacing.sm}` 8px · `{spacing.md}` 12px · `{spacing.lg}` 16px · `{spacing.xl}` 20px · `{spacing.xxl}` 24px ·...

## Do & Avoid
- Keep `{colors.primary}` to identity duty — the logo block and the eyebrow bar — and let black pills carry every action.
- Reserve `{colors.live-red}` strictly for live/breaking state: badges, bands, timeline dots.
- Open every editorial section with the `section-eyebrow-lockup` (orange bar + 300-weight uppercase label).
- Keep the news surface flat: hairline rules and weight contrast, never shadows or tonal cards.
- Run photography dense and this system in article grids; save `{rounded.md}` for carousels and thumbs.
