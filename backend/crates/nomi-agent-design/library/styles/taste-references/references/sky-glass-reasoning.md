# Taste Card: Sky Glass Reasoning
- **Category:** AI & Agents | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Montserrat, DM Sans
- **Best For:** AI chat interfaces, pale sky hero stages, frosted prompt boxes, developer model portals

An analysis of this design language — a quiet research-lab front door built around one glass prompt box floating in a pale blue sky, thin geometric Montserrat headlines over DM Sans interface text, a single cobalt blue reserved for the send action, and a...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f9f8f8;
  --taste-surface: #ffffff;
  --taste-surface-2: #c0d0ee;
  --taste-ink: #1e232c;
  --taste-ink-muted: #575757;
  --taste-line: #152443;
  --taste-accent: #4176e6;
  --taste-accent-ink: #ffffff;
  --taste-sky-haze: #becfea;
  --taste-glass: #ebf2f9;
  --taste-sans: 'Montserrat', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Montserrat` — 50px / w400 / lh 77.5px
- **card-title:** `DM Sans` — 20px / w400 / lh 30px / ls -0.2px
- **body:** `DM Sans` — 16px / w400 / lh 25.6px
- **button:** `DM Sans` — 15px / w500 / lh 18px
- **caption:** `DM Sans` — 14px / w400 / lh 21px
- **display-harness:** `Montserrat` — 40px / w400 / lh 60px / ls -0.8px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `10px`, md: `12px`, lg: `16px`, chip: `18px`, xl: `24px`.
- `{colors.primary}` fill, `{colors.on-primary}` up-arrow, `{rounded.full}`, 36px this system, no border or shadow, 12px in from the card's right and bottom edges.
- `{colors.primary-tint}` fill, 1px 30% cobalt outline, `{colors.primary}` label in `{typography.chip}`, `{rounded.chip}`, padding 0px 12px, 34px tall, globe icon first, 8px right of...

## Do & Avoid
- Keep `{colors.primary}` for `button-send` and the active `button-toggle-active`; everything else stays neutral.
- Set display lines in Montserrat at weight 400, as in `{typography.display}`; let size, not weight, carry them.
- Put translucent `button-glass-pill` buttons on the sky, so the blur shows through.
- Separate `news-list-item` and `research-row` entries with a single `{colors.hairline}` rule.
- On dark pages pair `button-light` with `button-dark-pill`, never with a cobalt fill.
