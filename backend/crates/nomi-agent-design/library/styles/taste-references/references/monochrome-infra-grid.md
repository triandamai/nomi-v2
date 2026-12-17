# Taste Card: Monochrome Infra Grid
- **Category:** Cloud & Data Infra | **Archetype:** swiss-grid | **Mode:** dark | **Fonts:** Inter
- **Best For:** infrastructure automation, security vaults, enterprise black-and-white technical systems

An enterprise-infrastructure marketing canvas built around a near-black ground (#000000) and a system of per-product accent colors — Terraform purple, Vault yellow, Consul pink, Waypoint cyan, Vagrant blue — that act as identity tokens rather than...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #000000;
  --taste-surface: #15181e;
  --taste-surface-2: #1f232b;
  --taste-ink: #ffffff;
  --taste-ink-muted: #b2b6bd;
  --taste-line: #3b3d45;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-success: #00ca8e;
  --taste-warning: #ffcf25;
  --taste-danger: #e62b1e;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 80px / w700 / lh 1.17 / ls -2.5px
- **display-lg:** `Inter` — 56px / w700 / lh 1.18 / ls -1.6px
- **headline:** `Inter` — 28px / w600 / lh 1.21 / ls -0.6px
- **card-title:** `Inter` — 22px / w600 / lh 1.18 / ls -0.4px
- **body:** `Inter` — 16px / w500 / lh 1.50
- **button:** `Inter` — 14px / w600 / lh 1.29

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, xxl: `24px`.
- **3D product visuals** — isometric purple cubes (Terraform), translucent yellow safes (Vault), and similar product-tinted illustrations sit in the right column of hero sections.
- **1px translucent gray hairlines** are the dominant edge — borders are visible without competing.
- **Base unit**: 8px (the primary increments are 4 / 8 / 12 / 16 / 24 / 32 / 48).
- **Tokens (front matter)**: `{spacing.hair}` 1px · `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px ·...

## Do & Avoid
- Reserve `{colors.canvas}` (black) and `{colors.surface-1}` (charcoal) as the system's two anchor surfaces. Every band of the page is one or the other.
- When introducing a section about a specific this system product, use that product's `{colors.product-*}` token consistently — for the section pill, the CTA button, and (where...
- Use `{rounded.md}` 8px on CTA buttons; this system brand reads as engineered, not consumer.
- Pair tight display line-heights (1.17–1.21) with relaxed body line-heights (1.50–1.71). The contrast IS the brand voice.
- Use the eyebrow typography (`{typography.eyebrow}`, uppercase, 0.6px tracking) above every meaningful section.
