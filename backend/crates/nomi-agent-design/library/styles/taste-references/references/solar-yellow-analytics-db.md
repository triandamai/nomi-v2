# Taste Card: Solar Yellow Analytics DB
- **Category:** Cloud & Data Infra | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** real-time analytics databases, high-contrast dark docs, bold yellow signal accent

A high-performance database interface anchored on near-pure black canvas with electric yellow as the brand voltage. White typography in confident sans, yellow CTAs, and yellow-text stat numbers carry the brand voice across every page. Code blocks and...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #0a0a0a;
  --taste-surface: #121212;
  --taste-ink: #ffffff;
  --taste-ink-muted: #888888;
  --taste-line: #2a2a2a;
  --taste-accent: #faff69;
  --taste-accent-ink: #0a0a0a;
  --taste-success: #22c55e;
  --taste-warning: #f59e0b;
  --taste-danger: #ef4444;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 72px / w700 / lh 1.05 / ls -2.5px
- **display-lg:** `Inter` — 56px / w700 / lh 1.1 / ls -2px
- **button:** `Inter` — 14px / w600 / lh 1
- **caption:** `Inter` — 13px / w500 / lh 1.4
- **display-md:** `Inter` — 40px / w700 / lh 1.15 / ls -1.5px
- **display-sm:** `Inter` — 32px / w700 / lh 1.2 / ls -1px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, pill: `9999px`, full: `9999px`.
- Code-window cards carry their own internal product chrome — line numbers, syntax highlighting, status bars at the bottom — adding visual density without external shadows.
- The yellow-on-black contrast does most of the elevation work for CTAs.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...
- **Section padding:** `{spacing.section}` (96px) between major bands.

## Do & Avoid
- Anchor every page on the black canvas. The yellow + black pairing is the brand voltage.
- Reserve `{colors.primary}` (yellow) for primary CTAs, stat-callout numbers, and full-bleed yellow CTA bands. The yellow's scarcity at the element level + abundance at the band level is...
- Use Inter at weight 700 for every display headline, with -1 to -2.5px letter-spacing.
- Show actual SQL code blocks inside `{component.code-window-card}` — this system is a database; show the query, don't paint marketing illustrations of queries.
- Use `{component.stat-callout}` numbers to establish credibility (community size, contributors, performance benchmarks). The yellow stat numbers are signature.
