# Taste Card: Paper Grain ORM Studio
- **Category:** Cloud & Data Infra | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Sora, Inter
- **Best For:** ORM and schema studios, soft white cards on paper grain, near-black pill CTAs

An analysis of this design language — a bright white developer-platform site built from soft-cornered white cards on a paper-grain canvas, near-black pill CTAs, Sora display type over Inter body copy, and a three-this system prism of cyan, yellow and coral...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f5f5f5;
  --taste-ink: #151515;
  --taste-ink-muted: #646567;
  --taste-line: #e5e5e5;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-on-ink-strong: #f9faf5;
  --taste-tone-1: #3a3b3c;
  --taste-surface-mist: #f4f7f7;
  --taste-sans: 'Sora', system-ui, -apple-system, sans-serif;
  --taste-radius: 10px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Sora` — 62px / w500 / lh 1.06
- **body:** `Inter` — 16px / w380 / lh 1.5
- **button:** `Inter` — 16px / w600 / lh 1.5
- **caption:** `Inter` — 12px / w500 / lh 1.33
- **display-product:** `Sora` — 56px / w500 / lh 1.06
- **heading-xl:** `Sora` — 48px / w500 / lh 1.1

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `8px`, md: `10px`, lg: `14px`, xl: `18px`, xxl: `20px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.full}`, padding 12px 24px, 48px tall, white inset highlight, deep drop shadow and a faint...
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button-lg}`, `{rounded.full}`, padding 16px 32px, 58px tall; shadow and rim as `button-primary`, with a "Free tier...

## Do & Avoid
- Use `{colors.primary}` black for every main action and pair it with `button-outline` at the same height; the brand has no coloured buttons.
- Keep the prism trio (`{colors.prism-cyan}`, `{colors.prism-yellow}`, `{colors.prism-coral}`) in that order wherever three items appear, as in `check-row`.
- Build containers as `{colors.canvas}` cards with a 1px `{colors.hairline-soft}` edge and `{rounded.xl}` corners.
- Set every headline in Sora 500 and every paragraph in Inter 380 in `{colors.ink}` or `{colors.ink-muted}`.
- Mark product areas with an `eyebrow-dot` whose hue matches the product: cyan ORM, yellow Postgres, coral Compute.
