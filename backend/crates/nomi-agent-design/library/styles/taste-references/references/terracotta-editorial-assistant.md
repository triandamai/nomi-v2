# Taste Card: Terracotta Editorial Assistant
- **Category:** AI & Agents | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Newsreader, DM Sans
- **Best For:** AI assistants, calm writing workspaces, warm parchment productivity apps, knowledge tools

A warm-canvas editorial interface for this system product. The system anchors on a tinted cream canvas with serif display headlines, warm coral CTAs, and dark navy product surfaces (code editor mockups, model showcase cards). Brand voltage comes from the...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #faf9f5;
  --taste-surface: #f5f0e8;
  --taste-ink: #141413;
  --taste-ink-muted: #6c6a64;
  --taste-line: #e6dfd8;
  --taste-accent: #cc785c;
  --taste-accent-ink: #ffffff;
  --taste-success: #5db872;
  --taste-warning: #d4a017;
  --taste-danger: #c64545;
  --taste-sans: 'Newsreader', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Newsreader` — 64px / w400 / lh 1.05 / ls -1.5px
- **display-lg:** `Newsreader` — 48px / w400 / lh 1.1 / ls -1px
- **button:** `DM Sans` — 14px / w500 / lh 1
- **caption:** `DM Sans` — 13px / w500 / lh 1.4
- **display-md:** `Newsreader` — 36px / w400 / lh 1.15 / ls -0.5px
- **display-sm:** `Newsreader` — 28px / w400 / lh 1.2 / ls -0.3px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`, pill: `9999px`.
- This system spike-mark glyph (4-spoke radial asterisk) appears as a small black mark in the brand wordmark and inline as a content marker.
- Code editor mockups carry their own internal depth: syntax-highlighted text in muted blues / oranges / grays, line numbers in `{colors.muted-soft}`, status bars at the bottom in...
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}`...
- **Section padding:** `{spacing.section}` (96px) — modern-SaaS rhythm.

## Do & Avoid
- Anchor every page on the cream canvas. Pure white reads as "any other AI tool"; the warm tint is the brand differentiator.
- Use Newsreader serif for every display headline. Pair with DM Sans sans body. Negative letter-spacing on display sizes is non-negotiable.
- Reserve `{colors.primary}` (coral) for primary CTAs and full-bleed `{component.callout-card-coral}` moments. Don't paint accent moments coral elsewhere.
- Use `{component.product-mockup-card-dark}` and `{component.code-window-card}` to show actual this system product chrome. Don't paint marketing illustrations of code when you can show...
- Pair `{component.feature-card}` (cream) with `{component.product-mockup-card-dark}` (navy) in alternating bands. The cream-to-dark rhythm is the brand's pacing mechanism.
