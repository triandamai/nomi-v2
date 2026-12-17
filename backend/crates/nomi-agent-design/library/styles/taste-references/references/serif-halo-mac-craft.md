# Taste Card: Serif Halo Mac Craft
- **Category:** Design & Creative | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Newsreader, Inter
- **Best For:** native desktop creative tools, editorial serif over crisp sans, glossy black pills

An analysis of this design language — a calm, designer-first Mac brand that sets Newsreader serif headlines over Inter on soft grey canvases, uses glossy black pills with pastel gradient halos for its key calls to action, and arranges product stories in...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f5f5f5;
  --taste-surface: #ffffff;
  --taste-ink: #fc7a9b;
  --taste-ink-muted: #f2f2f2;
  --taste-line: #e6e6e6;
  --taste-accent: #151515;
  --taste-accent-ink: #ffffff;
  --taste-halo-violet: #b47eee;
  --taste-halo-amber: #f7bd2f;
  --taste-halo-peach: #f8a57e;
  --taste-sans: 'Newsreader', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Newsreader` — 136px / w500 / lh 129.2px / ls -2.72px
- **display:** `Newsreader` — 76px / w500 / lh 76px / ls -1.5px
- **body:** `Inter` — 16px / w400 / lh 24px
- **button:** `Inter` — 16px / w600 / lh 24px
- **caption:** `Inter` — 15px / w400 / lh 24px
- **statement:** `Newsreader` — 88px / w600 / lh 88px / ls -1.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `6px`, sm: `8px`, md: `12px`, field: `16px`, lg: `20px`.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 56px · `{spacing.section}`...
- Bento cards pad `{spacing.xl}` on three sides; testimonials pad 52px; pricing panels pad 56–68px. Grid cards sit `{spacing.lg}` apart and chapters about `{spacing.section}`.

## Do & Avoid
- Set every headline in Newsreader 500 with size-scaled negative tracking.
- Render primary actions as glossy black pills.
- Reserve halo rings for one "Get started for free" per page.
- Open chapters with a tinted capsule, serif title and right-aligned pill.
- Mix light and dark bento cards and let imagery bleed off the bottom.
