# Taste Card: Dark Listening Room Serif
- **Category:** Media & Consumer | **Archetype:** dark-technical | **Mode:** hybrid | **Fonts:** Inter
- **Best For:** audio creation tools, music studios, near-black listening room with ivory pills and editorial serif

An analysis of this design language — a dark, listening-room interface where ivory pill buttons and a light Newsreader serif sit on near-black, cover art supplies the color, and grainy gold, red and magenta auras glow behind the hero, the app section and...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #101012;
  --taste-surface: #000000;
  --taste-ink: #fd429c;
  --taste-ink-muted: #a3a3a3;
  --taste-line: #303032;
  --taste-accent: #f7f4ef;
  --taste-accent-ink: #101012;
  --taste-aura-pink: #e64468;
  --taste-aura-orange: #e66121;
  --taste-premier-pink: #fd9fcb;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **card-title:** `Inter` — 20px / w500 / lh 24px / ls -0.2px
- **body:** `Inter` — 18px / w400 / lh 28px
- **button:** `Inter` — 15px / w500 / lh 24px
- **caption:** `Inter` — 12px / w500 / lh 16px
- **display-giant:** `Inter` — 140px / w500 / lh 121.8px / ls -3.68px
- **display-hero:** `Inter` — 72px / w500 / lh 72px / ls -0.96px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `12px`, lg: `16px`, xl: `20px`.
- **Tokens**: `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 20px · `{spacing.xl}` 24px · `{spacing.xxl}` 32px · `{spacing.section}`...
- An 8px rhythm: plan cards pad 20px, stat and app cards 24px, pills 8px by 16px. Sections end with 120px of bottom padding.

## Do & Avoid
- Keep every page on `{colors.canvas}` and let cover art bring the color.
- Use the ivory `{colors.primary}` pill for the one main action in each section.
- Set emotional headlines in Newsreader Light, large and tightly tracked.
- Use Neue Montreal Medium for every button, nav link and card title.
- Put color behind content as grainy blurred auras that fade to canvas.
