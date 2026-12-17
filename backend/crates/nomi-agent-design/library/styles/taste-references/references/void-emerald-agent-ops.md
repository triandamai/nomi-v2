# Taste Card: Void Emerald Agent Ops
- **Category:** AI & Agents | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Inter
- **Best For:** agent frameworks, terminal-native dark dashboards, emerald status telemetry

An inspired interpretation of this design language — a developer-focused AI agent engineering platform whose surface is an unrelenting near-black canvas broken only by a single electric-green brand accent, code-editor mockups inside the hero, and a precise...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #101010;
  --taste-ink: #f2f2f2;
  --taste-line: #3d3a39;
  --taste-accent: #00d992;
  --taste-accent-ink: #101010;
  --taste-primary-soft: #2fd6a1;
  --taste-primary-deep: #10b981;
  --taste-ink-strong: #ffffff;
  --taste-body: #bdbdbd;
  --taste-mute: #8b949e;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter` — 60px / w400 / lh 60px / ls -0.65px
- **display-lg:** `Inter` — 36px / w400 / lh 40px / ls -0.9px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **display-md:** `Inter` — 24px / w700 / lh 32px / ls -0.6px
- **display-sm:** `Inter` — 20px / w600 / lh 28px
- **eyebrow-mono:** `Inter` — 14px / w600 / lh 20px / ls 2.52px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, pill: `9999px`, full: `9999px`.
- Hairline cards on dark canvas — the brand's only true elevation mode.
- A 2 px solid `{colors.primary}` green border occasionally marks "featured" or "active" status on a card.
- **Base unit**: 4 px; small 5 / 6.4 px values appear inside code-mockup line-height compensation.
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 20 px · `{spacing.2xl}` 24 px ·...

## Do & Avoid
- Reserve `{colors.primary}` (`#00d992`) for every primary CTA, the lightning logo glyph, and live-status indicators. The green is the brand's centre of gravity.
- Use the dark `{colors.canvas}` (`#101010`) as the only page surface. There is no light-mode rhythm.
- Build cards with 1 px `{colors.hairline}` borders, not shadows. Hairlines on dark IS the brand's elevation system.
- Pair Inter (sentence-case) with JetBrains Mono (inline code, command snippets). Every uppercase moment uses Inter at weight 600 with `2.52 px` tracking — not a separate mono.
- Use `{rounded.sm}` 6 px for buttons, `{rounded.md}` 8 px for cards, `{rounded.pill}` 9999 px only for inline status tags.
