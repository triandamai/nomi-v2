# Taste Card: Hairline Violet Bundler
- **Category:** Developer Tools & IDEs | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** frontend build tools, dark hairline-ruled feature cells, fast technical sites

An analysis of this design language — a dark, ruled marketing page where a near-black canvas is sliced into hairline-framed cells, a grainy electric-violet texture carries every moment of color, and APK Protocol headlines sit over quiet Inter copy; behind...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #16171d;
  --taste-surface: #14121a;
  --taste-ink: #db2777;
  --taste-ink-muted: #867e8e;
  --taste-line: #3b3440;
  --taste-accent: #6b1eb9;
  --taste-accent-ink: #ffffff;
  --taste-hairline-soft: #2e2e32;
  --taste-ink-soft: #b9b9bb;
  --taste-ink-subtle: #98989f;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 11px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 60px / w500 / lh 67.2px / ls -3px
- **body:** `Inter` — 16px / w400 / lh 28px
- **button:** `Inter` — 16px / w500 / lh 22.4px
- **caption:** `Inter` — 12px / w500 / lh 20px
- **heading-section:** `Inter` — 48px / w500 / lh 48px / ls -1.2px
- **heading-page:** `Inter` — 48px / w500 / lh 56px / ls -0.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `11px`, lg: `12px`, full: `9999px`.
- **Base unit**: 8px with 4px and 12px steps; component padding sits at 8px 16px for buttons and 40px 32px for cards.
- **Section padding**: `{spacing.section}` (112px) vertical with 40px sides on statement sections; 120px on testimonial and sponsor sections.
- `{colors.canvas}` fill, `{colors.ink}` label in `{typography.button}`, `{rounded.sm}`, padding 8px 16px, 38px tall. A 3px violet-texture ring at `{rounded.md}` surrounds it, the only...
- `{colors.canvas}` fill behind a 1px `{colors.hairline}` outline, `{colors.ink}` label in `{typography.button}`, `{rounded.sm}`, padding 8px 16px, 38px tall; no ring or icon.

## Do & Avoid
- Frame every home section with 1px `{colors.hairline}` rules on `{colors.canvas}`, as `section-frame` does, and leave the interior mostly empty.
- Use the grainy violet texture for `feature-media-panel`, the `cta-band` and the ring of `button-primary-glow` only.
- Keep all buttons 38px tall at `{rounded.sm}` with `{typography.button}`.
- Set headlines in APK Protocol at weight 500 with negative tracking, copy in Inter, labels in uppercase `{typography.eyebrow}`.
- Mute supporting text to `{colors.ink-soft}` or `{colors.ink-muted}` so white headlines lead.
