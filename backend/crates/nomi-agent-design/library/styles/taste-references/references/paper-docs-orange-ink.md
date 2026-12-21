# Taste Card: Paper Docs Orange Ink
- **Category:** Productivity & SaaS | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** knowledge bases, technical documentation portals, paper-white reading with warm orange

An analysis of this design language — a bright, paper-white documentation brand where warm near-black pill buttons do the work, a single hot orange marks the key phrase of each headline, every badge and every mono eyebrow, and soft stone greys build...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #efeeed;
  --taste-surface-2: #fff6f3;
  --taste-ink: #1c1917;
  --taste-ink-muted: #57534d;
  --taste-line: #ffddd1;
  --taste-accent: #1c1917;
  --taste-accent-ink: #ffffff;
  --taste-tone-1: #fe551b;
  --taste-accent-wash: #fff8f6;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 10px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 45px / w500 / lh 1 / ls -0.9px
- **headline:** `Inter` — 38px / w500 / lh 1 / ls -0.76px
- **body:** `Inter` — 16px / w500 / lh 1.5
- **button:** `Inter` — 16px / w500 / lh 1 / ls -0.48px
- **caption:** `Inter` — 12px / w500 / lh 1.6
- **heading-lg:** `Inter` — 32px / w500 / lh 1.2 / ls -0.64px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `10px`, lg: `12px`, xl: `16px`.
- Content column of about 1160px, centred, with 40px side gutters at 1280–1440px.
- The navigation floats as a 1176px rounded bar (48px tall) at the top of the page.

## Do & Avoid
- Use `{colors.primary}` pills for the one main action in a section and pair them with a `{colors.surface-muted}` pill for the alternative.
- Keep all buttons, badges and chips fully rounded (`{rounded.pill}` for buttons, `{rounded.full}` for badges).
- Reserve `{colors.accent}` for highlight words, badges, eyebrows, stat figures and the featured pricing outline.
- Set headlines in `Inter` 500 with negative tracking; never bold them.
- The reference used orange mono uppercase section labels; prefer sentence-case headings and whitespace unless reconstructing an exact reference.
