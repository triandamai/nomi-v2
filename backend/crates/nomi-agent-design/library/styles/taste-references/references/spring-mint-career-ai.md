# Taste Card: Spring Mint Career AI
- **Category:** AI & Agents | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Space Grotesk, Inter
- **Best For:** job search platforms, recruiting SaaS, consumer career matchers, fresh mint accents

An analysis of this design language — an AI job-hunting platform built on an energetic spring-mint green against black and white, with pale-mint section bands carrying the page rhythm. Bold condensed Space Grotesk display headings pair with a clean Inter...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f2f4f5;
  --taste-ink: #000000;
  --taste-ink-muted: #86909c;
  --taste-line: #e5e7eb;
  --taste-accent: #00f0a0;
  --taste-accent-ink: #000000;
  --taste-canvas-mint: #ecffe0;
  --taste-sans: 'Space Grotesk', system-ui, -apple-system, sans-serif;
  --taste-radius: 16px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Space Grotesk` — 80px / w700 / lh 1.05 / ls -1px
- **heading-1:** `Space Grotesk` — 60px / w700 / lh 1.1 / ls -0.5px
- **heading-2:** `Space Grotesk` — 48px / w700 / lh 1.15
- **button:** `Inter` — 16px / w600 / lh 1
- **caption:** `Inter` — 13px / w500 / lh 1.4
- **heading-3:** `Space Grotesk` — 38px / w700 / lh 1.2

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `12px`, md: `16px`, lg: `24px`, xl: `28px`, pill-nav: `18px`.
- **Tokens (front matter)**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px ·...
- Feature cards sit at `{spacing.lg}`; full-width bands breathe at `{spacing.section}`; the large primary pill uses a wide `{spacing.sm} {spacing.section}` padding.
- Background `{colors.ink}`, white label `{colors.on-dark}`, type `{typography.button}`, rounded `{rounded.lg}`, wide padding `{spacing.sm} {spacing.section}`.
- Background `{colors.ink}`, white label `{colors.on-dark}`, type `{typography.nav-link}`, rounded `{rounded.pill-nav}`, padding `{spacing.xxs} {spacing.md}`.

## Do & Avoid
- Reserve `{colors.primary}` for the logo, links, the signature green pill, and highlights — the one electric accent that carries the brand.
- Carry section rhythm on the pale-mint band (`{colors.canvas-mint}`), alternating with white and full-black bands.
- Use black pills (`{rounded.lg}`) for primary CTAs and the mint-green pill (`{rounded.pill}`) for the one signature accent action.
- Pair heavy Space Grotesk headlines (`{typography.display}`) with light Inter body (`{typography.body-lg}`) for confident-yet-quiet hierarchy.
- Float product-mockup cards (`{rounded.card}`) on soft shadows over the mint bands to demo AI features.
