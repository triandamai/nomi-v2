# Taste Card: Terminal Dark Coder
- **Category:** AI & Agents | **Archetype:** dark-technical | **Mode:** light | **Fonts:** JetBrains Mono
- **Best For:** CLI coding tools, developer terminal apps, ultra-minimal dark documentation

A light-ground developer CLI landing page built around a single monospace family and one dark terminal frame.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fdfcfc;
  --taste-surface: #f8f7f7;
  --taste-ink: #201d1d;
  --taste-line: #646262;
  --taste-accent: #201d1d;
  --taste-accent-ink: #fdfcfc;
  --taste-accent-hover: #0056b3;
  --taste-success: #30d158;
  --taste-warning: #ff9f0a;
  --taste-danger: #ff3b30;
  --taste-sans: 'JetBrains Mono', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `JetBrains Mono` — 38px / w700 / lh 1.5
- **heading-md:** `JetBrains Mono` — 16px / w700 / lh 1.5
- **body-md:** `JetBrains Mono` — 16px / w400 / lh 1.5
- **body-strong:** `JetBrains Mono` — 16px / w500 / lh 1.5
- **body-tight:** `JetBrains Mono` — 16px / w500 / lh 1
- **link-md:** `JetBrains Mono` — 16px / w400 / lh 1.5

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `4px`, full: `9999px`.
- **ASCII block-pixel wordmark** — a 5-row block of monospaced character cells rendered in the primary nav and as the centerpiece of the hero TUI mockup.
- **Hero TUI mockup** — full-bleed `{colors.surface-dark}` rectangle containing a faux terminal interface: ASCII wordmark, a `tui-prompt-row` showing a Build command line, and `tab switch...
- **Base unit:** 8px (with finer 1/2/4px steps available for tight inline gaps).
- **Tokens (front matter):** `{spacing.xxs}` (1px) · `{spacing.xs}` (4px) · `{spacing.sm}` (8px) · `{spacing.md}` (12px) · `{spacing.lg}` (16px) · `{spacing.xl}` (24px) · `{spacing.xxl}`...

## Do & Avoid
- Render every text role in JetBrains Mono. The single-font decision is the entire identity.
- Keep `{colors.canvas}` (`#fdfcfc`) as the only body background. Don't introduce gray section bands.
- Use ASCII bracket markers (`[+]`, `[-]`, `[x]`, `+`, `−`) as bullets, toggles, and section glyphs. They are the brand's only iconography.
- Anchor the dark `{component.hero-tui-mockup}` exactly once per landing page as the hero centerpiece. Never use the dark surface for body content.
- Reserve `{colors.accent}` (accent Blue) and semantic status tones for in-TUI states; marketing chrome stays monochrome.
