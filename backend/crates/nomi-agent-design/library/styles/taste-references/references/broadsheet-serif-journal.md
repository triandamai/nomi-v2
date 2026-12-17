# Taste Card: Broadsheet Serif Journal
- **Category:** Media & Consumer | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter Tight, Inter
- **Best For:** editorial magazines, long-form journalism, paper-white broadsheet density with ink-blue links

An inspired interpretation of this design language — a flagship technology-magazine brand whose surface is a strict editorial duet of stark black wordmark on white canvas, anchored by a tall narrow custom display serif for hero headlines, a humanist serif...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #000000;
  --taste-line: #e0e0e0;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-ink-soft: #1a1a1a;
  --taste-body: #757575;
  --taste-canvas-soft: #f5f5f5;
  --taste-link: #057dbc;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-lg:** `Inter Tight` — 48px / w400 / lh 50.4px / ls -0.4px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **display-hero:** `Inter Tight` — 64px / w400 / lh 59.52px / ls -0.5px
- **display-md:** `Inter Tight` — 32px / w400 / lh 35.2px / ls -0.3px
- **display-sm:** `Inter Tight` — 26px / w400 / lh 28.08px
- **display-xs:** `Inter` — 20px / w700 / lh 24px / ls -0.28px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, full: `9999px`.
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 20 px · `{spacing.2xl}` 24 px ·...
- **Section padding**: hero / story grid use `{spacing.4xl}` 48 px top/bottom on desktop.
- Background `{colors.primary}`, text `{colors.on-primary}`, label `{typography.button-md}` (Apercu 16 px / 700 / 0.3 px tracking), padding `{spacing.md} {spacing.xl}`, shape...
- Background `{colors.canvas}`, text `{colors.ink}`, 1 px solid `{colors.ink}` border, same typography / padding / shape.

## Do & Avoid
- Reserve `{colors.primary}` black for the wordmark, every CTA, and the footer fill. The brand IS the strict black-on-white duet.
- Set hero headlines in `{typography.display-hero}` (WiredDisplay 64 px weight 400). The proprietary serif IS the brand's typographic signature.
- Use `{rounded.none}` 0 px on every button and form input. The brand reads as a printed magazine — this system corners are non-negotiable.
- Pair WiredDisplay (serif display) with BreveText (serif body) and Apercu (sans labels). Three faces, three roles.
- Render story rows with `{colors.hairline}` 1 px dividers — the brand's only elevation cue.
