# Taste Card: Prompt Canvas Monochrome
- **Category:** AI & Agents | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter Tight, Inter
- **Best For:** AI UI builders, single-prompt workspaces, crisp off-white developer tools

An analysis of v0's design language — a near-monochrome product site on an off-white canvas, where a single prompt box carries the home page, Inter Tight headlines run with tight negative tracking, every surface is a white panel edged by a faint hairline,...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fafafa;
  --taste-surface: #ffffff;
  --taste-ink: #171717;
  --taste-ink-muted: #f2f2f2;
  --taste-line: #ebebeb;
  --taste-accent: #171717;
  --taste-accent-ink: #ffffff;
  --taste-hairline-strong: #e4e4e7;
  --taste-input-border: #c9c9c9;
  --taste-ink-black: #000000;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 72px / w600 / lh 72px / ls -4.32px
- **display:** `Inter Tight` — 64px / w450 / lh 64px / ls -3.84px
- **card-title:** `Inter Tight` — 20px / w600 / lh 26px / ls -0.4px
- **body:** `Inter Tight` — 16px / w400 / lh 24px
- **button:** `Inter` — 14px / w500 / lh 20px
- **caption:** `Inter Tight` — 13px / w400 / lh 16px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xxs: `2px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`.
- `{colors.primary}` fill and 1px border, `{colors.on-primary}` label in `{typography.button}`, `{rounded.sm}`, padding 0 12px, 32px tall.
- `{colors.surface}` fill with a 1px `{colors.hairline-strong}` border, `{colors.ink}` label in `{typography.button}`, `{rounded.sm}`, padding 0 12px, 32px tall, sitting directly left of...

## Do & Avoid
- Keep `{colors.primary}` for the one most important action in a view: "Sign Up" in the header, the Plus tier's "Select Plan", "Talk to an expert".
- Pair every near-black button with a `button-pill-outline` or `button-header-outline` on `{colors.surface}` and a hairline.
- Use `{rounded.sm}` rectangles in the top bar and app shell, `{rounded.full}` pills in page content.
- Set headlines in Inter Tight with negative tracking scaled to size, as in `{typography.heading-xl}` (−3.36px at 56px).
- Build cards as `{colors.surface}` panels on `{colors.canvas}` with a 1px `{colors.hairline}` border, like `feature-card`.
