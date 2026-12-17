# Taste Card: Document CI Manual
- **Category:** Developer Tools & IDEs | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Newsreader, Inter
- **Best For:** open-source documentation sites, classic technical manuals, clean release pages

An analysis of this design language — a plain, document-first open-source site on white, framed by a charcoal top bar and a saturated cerulean footer, where a Georgia serif wordmark and the butler mascot carry the personality and every action is a soft...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f9f9fa;
  --taste-surface-2: #e5f0fe;
  --taste-ink: #000c1a;
  --taste-ink-muted: #476485;
  --taste-line: #e5e6e8;
  --taste-accent: #006cf6;
  --taste-accent-ink: #ffffff;
  --taste-secondary-tint: #eceff3;
  --taste-nav-active: #0070eb;
  --taste-sans: 'Newsreader', system-ui, -apple-system, sans-serif;
  --taste-radius: 10.56px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Newsreader` — 64px / w700 / lh 73px
- **heading-1:** `Inter` — 32px / w700 / lh 38.4px
- **heading-2:** `Inter` — 28px / w700 / lh 33.6px
- **card-title:** `Inter` — 20.8px / w650 / lh 31.2px
- **body:** `Inter` — 16px / w400 / lh 26.56px
- **button:** `Inter` — 14px / w450 / lh 23.24px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `4px`, xs: `5px`, toc: `10px`, md: `10.56px`, lg: `16px`.
- `{colors.primary-tint}` fill, `{colors.primary}` label in `{typography.button}`, `{rounded.md}`, padding 8px 18px, 39px tall. No border or shadow; over the grey hero the 10% blue wash...
- `{colors.secondary-tint}` fill, `{colors.ink}` label in `{typography.button}`, `{rounded.md}`, padding 8px 18px, 39px tall.

## Do & Avoid
- Use tinted pills for actions: `button-primary` on `{colors.primary-tint}` with a blue label, `button-secondary` on `{colors.secondary-tint}` with ink.
- Keep `top-bar` charcoal and `footer` cerulean on every page; they are the brand frame.
- Reserve Georgia for names: the wordmark, `{typography.display}` in `hero-band`, and `{typography.blog-title}`.
- Set body and lead copy at a 1.66 line height and weight 400–450 in system-ui.
- Mark the current section only with `nav-item-active` in `{colors.nav-active}` and this system corners.
