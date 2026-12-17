# Taste Card: Pastel Canvas Project Doc
- **Category:** Productivity & SaaS | **Archetype:** light-editorial | **Mode:** light | **Fonts:** DM Sans
- **Best For:** project management SaaS, candid document-like pages, warm marker highlights

An analysis of this design language — a plain-spoken, document-like marketing system built on a rotating pastel canvas, a single blue action colour, and a yellow marker-pen highlight that does the work most brands hand to headlines. Type is a fully fluid...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f5faf6;
  --taste-surface: #ffffff;
  --taste-surface-2: #f4f5f5;
  --taste-ink: #e1e5e8;
  --taste-ink-muted: #6d767b;
  --taste-line: #eaebec;
  --taste-accent: #2377d2;
  --taste-accent-ink: #ffffff;
  --taste-danger: #dd5942;
  --taste-highlight: #ffdc74;
  --taste-sans: 'DM Sans', system-ui, -apple-system, sans-serif;
  --taste-radius: 6.4287px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `DM Sans` — 41.9054px / w600 / lh 48.1913px / ls -0.942872px
- **body:** `DM Sans` — 15.2381px / w400 / lh 22.8571px / ls -0.285714px
- **caption:** `DM Sans` — 13.333px / w600 / lh 17.3328px / ls -0.149996px
- **heading:** `DM Sans` — 38.0952px / w600 / lh 43.8095px / ls -0.857142px
- **subheading:** `DM Sans` — 26.6674px / w600 / lh 34.6676px / ls -0.600016px
- **title:** `DM Sans` — 19.0483px / w600 / lh 28.5725px / ls -0.357156px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xxs: `2.66659px`, xs: `4.95238px`, sm: `5.71428px`, md: `6.4287px`, lg: `7.61904px`.
- **Base unit**: the scale is em-relative, anchored to the fluid root size. At a 1440px viewport the resolved steps are:
- **Tokens**: `{spacing.xs}` 9.14px · `{spacing.sm}` 12.19px · `{spacing.md}` 15.24px · `{spacing.neutral}` 22.86px · `{spacing.lg}` 30.48px · `{spacing.xl}` 45.71px · `{spacing.xxl}`...
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-sm}`, padding `12.1905px 14.4762px`, rounded `{rounded.sm}`, height 36px.
- Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.button-md}`, padding `13.7146px 16.286px`, rounded `{rounded.md}`.

## Do & Avoid
- Reserve `{colors.primary}` for actions. Every button, link, and CTA surface uses it; nothing decorative should.
- Spend `{colors.highlight}` on the customer's words, not your own. The marker exists to emphasise quoted sentiment.
- Express radius in `em` (`0.75em` and its fractions) so corners scale with type, matching `{rounded.sm}` through `{rounded.xxxl}` automatically.
- Use `{spacing.xxl}` as the page gutter on every page — it is the one constant holding the layouts this system.
- Reach for an inset ring inside the shadow stack when an edge is needed, keeping true borders for the FAQ divider alone.
