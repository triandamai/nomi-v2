# Taste Card: Ivory Serif Research
- **Category:** AI & Agents | **Archetype:** light-editorial | **Mode:** light | **Fonts:** DM Sans, Newsreader
- **Best For:** AI research labs, safety institutes, editorial tech essays, warm ivory reading apps

An analysis of this design language — a quiet, editorial research-lab site on warm ivory paper, where a sans-bold lead phrase runs straight into a serif sentence, every control is a small oat-toned pill or tab, collage artwork carries all the color, and...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #faf9f5;
  --taste-surface: #f5f4ed;
  --taste-ink: #141413;
  --taste-ink-muted: #5e5d59;
  --taste-line: #dedcd1;
  --taste-accent: #141413;
  --taste-accent-ink: #faf9f5;
  --taste-charcoal: #30302e;
  --taste-control-dark: #262624;
  --taste-surface-strong: #e8e6dc;
  --taste-sans: 'DM Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 10px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `DM Sans` — 17px / w400 / lh 25.5px
- **caption:** `DM Sans` — 13px / w400 / lh 20px / ls 0.13px
- **display-serif:** `Newsreader` — 80px / w500 / lh 1
- **display-sans:** `DM Sans` — 52px / w700 / lh 56px
- **statement-sans:** `DM Sans` — 41px / w600 / lh 51px / ls -0.41px
- **statement-serif:** `Newsreader` — 41px / w400 / lh 51px / ls -0.41px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `8px`, md: `10px`, lg: `12px`, xl: `16px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.body}`, `{rounded.md}`, padding 12px 24px, 36px tall, 1px border in the fill color; `button-secondary` sits 12px to...
- `{colors.surface-strong}` fill, `{colors.charcoal}` label in `{typography.body}`, `{rounded.md}`, padding 12px 24px, 36px tall, with a 1px `{colors.hairline}` outline.

## Do & Avoid
- Keep the page on `{colors.canvas}` ivory and group content with `{colors.surface-card}` fills or `{colors.hairline}` rules, never shadows.
- Open statements with a short `{typography.statement-sans}` phrase and continue in `{typography.statement-serif}` at the same size.
- Set long reading copy in `{typography.body-serif}` and interface text in the sans.
- Use `button-primary` once per view for the main action; pair it with `button-secondary`.
- Keep navigation as 28px `nav-pill` items with `{rounded.full}` and mark the current section with `nav-pill-active`.
