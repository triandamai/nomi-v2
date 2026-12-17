# Taste Card: Playful Telemetry Workbench
- **Category:** Cloud & Data Infra | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** product analytics, feature-flag consoles, tactile developer workbench SaaS

|

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #eeefe9;
  --taste-surface: #e5e7e0;
  --taste-ink: #23251d;
  --taste-line: #bfc1b7;
  --taste-accent: #f7a501;
  --taste-accent-ink: #23251d;
  --taste-primary-pressed: #dd9001;
  --taste-primary-active: #b17816;
  --taste-body: #4d4f46;
  --taste-charcoal: #33342d;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 36px / w700 / lh 1.5
- **display-lg:** `Inter` — 24px / w800 / lh 1.33 / ls -0.6px
- **heading-lg:** `Inter` — 21px / w700 / lh 1.4 / ls -0.5px
- **heading-md:** `Inter` — 20px / w700 / lh 1.4
- **heading-sm:** `Inter` — 18px / w700 / lh 1.5
- **heading-sm-mixed:** `Inter` — 18px / w600 / lh 1.56

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `2px`, sm: `4px`, md: `6px`, lg: `8px`, full: `9999px`.
- **Hand-drawn hedgehog mascots** — characters in various costumes (lab coat, terminal, lounge chair, magnifying glass, hammock, hat) scattered across pages as marginalia. Always rendered...
- **Pastel callout banners** — `{component.banner-tip-blue}` / `-green` / `-red` / `-purple` soft tinted side-rail panels inside doc articles, each prefixed with an emoji icon (💡 ✅ ⚠️ 📘)...
- **Base unit:** 8px (with finer 2/4/6px steps for tight inline gaps in callout banners and pill buttons).
- **Tokens (front matter):** `{spacing.xxs}` (2px) · `{spacing.xs}` (4px) · `{spacing.sm}` (8px) · `{spacing.md}` (12px) · `{spacing.lg}` (16px) · `{spacing.xl}` (24px) · `{spacing.xxl}`...

## Do & Avoid
- Use `{colors.canvas}` (cream — `#eeefe9`) as the page body. Never substitute pure white as the canvas.
- Reserve `{colors.primary}` (yellow-orange) for the primary CTA pill only. The "Get started — free" treatment is the brand's anchor.
- Render the brand wordmark with the hedgehog illustration alongside it, not as a stand-alone wordmark. The hedgehog IS the brand identity.
- Use this system Plex Sans Variable across every text role — body 400, emphasis 600/700, display 800.
- Stack content sections at `{spacing.section}` (80px) rhythm with no decorative dividers between them; let the cream canvas continue uninterrupted.
