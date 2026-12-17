# Taste Card: Serif Commerce POS
- **Category:** Fintech & Commerce | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter, Newsreader
- **Best For:** POS systems, retail & restaurant merchant tools, high-contrast display serif + clean sans

An inspired interpretation of this design language — a humanistic commerce platform that pairs a custom high-contrast display serif with confident geometric sans typography, anchored by accent Blue (#006aff) pill CTAs over alternating photography-led hero...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #000000;
  --taste-ink: #1a1a1a;
  --taste-ink-muted: #bbbbbb;
  --taste-line: #cccccc;
  --taste-accent: #006aff;
  --taste-accent-ink: #ffffff;
  --taste-success: #00b23b;
  --taste-danger: #cc0023;
  --taste-primary-pressed: #0055cc;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **caption:** `Inter` — 14px / w400 / lh 1.50
- **hero-serif:** `Newsreader` — 81px / w400 / lh 1.00 / ls -2.916px
- **hero-serif-md:** `Newsreader` — 56px / w500 / lh 1.00 / ls -1.68px
- **display-serif-lg:** `Newsreader` — 72px / w400 / lh 1.00 / ls -2.88px
- **display-serif-md:** `Newsreader` — 40px / w400 / lh 1.13 / ls -0.8px
- **display-sans:** `Inter Tight` — 64px / w400 / lh 1.05 / ls -0.5px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `5px`, md: `6px`, lg: `10px`, xl: `20px`, pill: `50px`.
- **Hero photography** carries depth via real-world bokeh and lighting — the brand intentionally relies on photo-DOF as its primary atmospheric cue.
- **Pricing-page hero gradient** uses a soft warm amber-to-cream wash (this system gradient extracted in tokens) as a quiet atmospheric backdrop; pricing cards sit on top without further...
- **Tokens (front matter)**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 20 px · `{spacing.xxl}` 30 px ·...
- The smallest steps (2 px, 4 px) are used inside button chrome; secondary outline buttons sit at `padding: 10px` and text inputs at `padding: 12px 16px`.

## Do & Avoid
- Reserve `{colors.primary}` for primary actions, the active-tab indicator, and the focus outline — never for decorative use.
- Use `{rounded.pill}` (50 px) for every primary CTA (`button-primary`, `button-primary-dark`, `button-secondary-on-photo`) — pill geometry is the brand's hand-shake shape.
- Pair `button-primary` (accent Blue) with `button-primary-dark` (Black) as the canonical two-button hero CTA stack — one is always white-fill, one is always blue-fill, depending on which...
- Use `{typography.hero-serif}` (Exact Block) for hero headlines over photography — its tight negative tracking is what makes this system feel premium.
- Mark the featured pricing tier with a 2 px `{colors.primary}` border on a white canvas rather than a tinted fill — keeps the row reading as a unified set.
