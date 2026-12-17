# Taste Card: Drafting Sheet CSS Grid
- **Category:** Developer Tools & IDEs | **Archetype:** swiss-grid | **Mode:** light | **Fonts:** Inter
- **Best For:** CSS/design utilities, precision hairline drafting grids, giant tight display type

An analysis of this system CSS's design language — a white drafting sheet ruled with almost invisible lines, huge tightly tracked Inter headlines, ghosted utility classes in Plex Mono between the lines, small black pills, sky, pink and fuchsia labels,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #ededee;
  --taste-surface-2: #e6f8ff;
  --taste-ink: #f6339a;
  --taste-ink-muted: #4a5565;
  --taste-line: #74d4ff;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-sky: #00a6f4;
  --taste-sky-deep: #00598a;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 96px / w400 / lh 1 / ls -4.8px
- **card-title:** `Inter` — 20px / w500 / lh 2
- **body:** `Inter` — 16px / w400 / lh 1.75
- **button:** `Inter` — 14px / w600 / lh 1.714
- **statement:** `Inter` — 56px / w400 / lh 1.071 / ls -1.4px
- **heading:** `Inter` — 40px / w500 / lh 1 / ls -2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- **xxs** (`{spacing.xxs}` — 4px): filters, tabs and between chips.
- **xs** (`{spacing.xs}` — 8px): inset of text from the column line, grey frames, gap between cards.
- `{colors.primary}` pill of 40px, `{rounded.pill}`, `{colors.on-primary}` `{typography.button}`, 16px sides; the arrow version has a thin 8px-spaced arrow. The search pill at its right is...
- `{colors.ink}`, full 416px width, same 40px height, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 8px 16px. It differs from the site's black only by its...

## Do & Avoid
- Set big headlines in regular weight with -5% tracking and line height 1.
- Run rules the full width of the window and let text sit on them.
- Use one color per eyebrow: sky, pink or fuchsia.
- Frame heavy objects with 8px of `{colors.hairline}`.
- Keep one small black pill per view and pair it with a ringed search.
