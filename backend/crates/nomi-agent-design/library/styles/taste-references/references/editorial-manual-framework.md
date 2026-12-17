# Taste Card: Editorial Manual Framework
- **Category:** Developer Tools & IDEs | **Archetype:** light-editorial | **Mode:** light | **Fonts:** DM Serif Display, Newsreader
- **Best For:** developer documentation, serif-accented technical guides, warm paper reading UI

An analysis of this design language — a quiet, editorial framework site on near-white paper, where DM Serif Display headlines and Georgia prose read like a printed manual, Fira Sans runs the interface, a single burnt-orange red marks every link and active...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #fdfdfd;
  --taste-ink: #262626;
  --taste-ink-muted: #666666;
  --taste-line: #ebebeb;
  --taste-accent: #d43008;
  --taste-accent-ink: #ffffff;
  --taste-logo-orange: #ff3e00;
  --taste-surface-bar: #fafafa;
  --taste-fill-sunken: #f2f2f2;
  --taste-sans: 'DM Serif Display', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `DM Serif Display` — 54px / w500 / lh 64.8px
- **body:** `Newsreader` — 16px / w400 / lh 24px
- **ui:** `Inter` — 16px / w400 / lh 24px
- **heading-md:** `DM Serif Display` — 30px / w500 / lh 36px
- **heading-sm:** `DM Serif Display` — 24px / w500 / lh 28.8px
- **body-lg:** `Newsreader` — 18px / w400 / lh 27px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, pill: `56px`, full: `9999px`.
- No fill, `{colors.primary}` label in `{typography.cta}` uppercase with a trailing arrow, this system corners `{rounded.none}`, padding 0, 30px tall. It is a text link styled as a button.
- `{colors.canvas}` fill, `{colors.ink}` label in `{typography.ui-sm}` uppercase, `{rounded.sm}`, padding 0 8px, 32px tall, with the level 2 border: 1px `{colors.fill-sunken}` top-left,...

## Do & Avoid
- Set headlines in `{typography.display}` DM Serif Display, sentence case, in `{colors.ink-display}`.
- Keep prose in Georgia `{typography.body-lg}` and interface labels in Fira Sans `{typography.ui-sm}`.
- Spend `{colors.primary}` only on text, underlines and 2px active bars, as in `nav-link-active` and `editor-tab-active`.
- Build tool controls as `button-raised` chips with the 1px/2px edge.
- Put code in a `code-block` with a `code-block-bar` filename strip.
