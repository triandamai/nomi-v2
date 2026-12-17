# Taste Card: Monochrome Edge Cloud
- **Category:** Developer Tools & IDEs | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Inter Tight
- **Best For:** cloud deployment platforms, developer dashboards, stark black-and-white precision

An inspired interpretation of this design language — a developer-platform brand whose surface is a stark black-and-ink duet on near-white canvas, broken at hero scale by a multi-color mesh gradient (cyan / blue / magenta / amber) that acts as the entire...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #171717;
  --taste-line: #ebebeb;
  --taste-accent: #171717;
  --taste-accent-ink: #ffffff;
  --taste-success: #0070f3;
  --taste-warning: #f5a623;
  --taste-danger: #ee0000;
  --taste-body: #4d4d4d;
  --taste-mute: #888888;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 48px / w600 / lh 48px / ls -2.4px
- **display-lg:** `Inter Tight` — 32px / w600 / lh 40px / ls -1.28px
- **caption:** `Inter Tight` — 12px / w400 / lh 16px
- **display-md:** `Inter Tight` — 24px / w600 / lh 32px / ls -0.96px
- **display-sm:** `Inter Tight` — 20px / w600 / lh 28px / ls -0.6px
- **body-lg:** `Inter Tight` — 18px / w400 / lh 28px / ls 0px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- **Mesh gradient as atmospheric depth**: the hero's multi-stop gradient is the brand's only "atmospheric" effect — applied as a flat 2-D backdrop rather than a 3-D illustration.
- **Polarity-flipped dark band as section-depth**: switching the surface from `{colors.canvas-soft}` to `{colors.primary}` (the deep ink) is the brand's chief depth cue between bands.
- **Base unit**: 4 px. The brand's `--Inter Tight-space` token is exactly 4 px and every captured value is a multiple of 4.
- **Tokens**: `{spacing.xxs}` 4 px · `{spacing.xs}` 8 px · `{spacing.sm}` 12 px · `{spacing.md}` 16 px · `{spacing.lg}` 24 px · `{spacing.xl}` 32 px · `{spacing.2xl}` 40 px ·...

## Do & Avoid
- Reserve `{colors.primary}` (`#171717`) for primary CTAs across the page. Black ink IS the conversion target.
- Use `{rounded.pill}` 100 px for every marketing-scale CTA and `{rounded.sm}` 6 px for nav-scale buttons. The two pill scales coexist deliberately.
- Set every headline in `{typography.display-*}` weight 600, sentence-case, often period-terminated. Aggressive negative tracking is part of the voice.
- Use the brand mesh gradient as atmospheric decoration at hero scale only — never miniaturise it to an icon, never reduce to a single colour.
- Layer stacked shadows (multiple small offsets with inset hairline) rather than single heavy drops. The brand's elevation is calmer than Material.
