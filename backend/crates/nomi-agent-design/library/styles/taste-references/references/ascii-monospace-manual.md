# Taste Card: ASCII Monospace Manual
- **Category:** Cloud & Data Infra | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** JetBrains Mono
- **Best For:** serverless databases, monospace technical manuals, ultra-clean plain-text engineering

An analysis of this design language — a database site typeset like a plain-text manual, with one 16px monospace size on off-white, one-pixel boxes, ASCII diagrams and dotted rules, orange for actions, blue for links and yellow for announcements.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fafafa;
  --taste-surface: #ffffff;
  --taste-ink: #414141;
  --taste-ink-muted: #737373;
  --taste-line: #c1c1c1;
  --taste-accent: #f35815;
  --taste-accent-ink: #ffffff;
  --taste-success: #13862e;
  --taste-ink-contrast: #000000;
  --taste-field-line: #818181;
  --taste-sans: 'JetBrains Mono', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `JetBrains Mono` — 16px / w400 / lh 1.5
- **button:** `JetBrains Mono` — 16px / w600 / lh 1
- **title:** `JetBrains Mono` — 16px / w700 / lh 1.5
- **body-strong:** `JetBrains Mono` — 16px / w600 / lh 1.5
- **medium:** `JetBrains Mono` — 16px / w500 / lh 1.5
- **button-lg:** `JetBrains Mono` — 16px / w600 / lh 1.5

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`.
- **Base unit**: 8px; the 24px line is the vertical module.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 16px · `{spacing.md}` 24px · `{spacing.lg}` 48px · `{spacing.xl}` 96px.
- `{colors.primary}` block, `{colors.on-primary}` label in `{typography.button}`, this system, padding 0 8px, 132×32px, no border. The outlined "View sandbox" and the plain "Sign in" stand...
- `{colors.primary}` fill, `{colors.on-primary}` label, this system corners. The same block with `{typography.button-lg}`, padding 0 16px, 40px tall; "Submit" is stretched to half the...

## Do & Avoid
- Set everything at 16px on a 24px line and change only weight and color.
- Separate sections with `dotted-rule` and list items with asterisks.
- Let boxes share 1px `{colors.rule}` edges.
- Use `{colors.link}` for links and chosen options, `{colors.primary}` for contact.
- Reverse text instead of adding a chip or button shape.
