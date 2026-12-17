# Taste Card: Acid Mint Tech Magazine
- **Category:** Media & Consumer | **Archetype:** bold-color | **Mode:** dark | **Fonts:** Space Grotesk, Inter
- **Best For:** tech magazines, editorial blogs, punchy display typography with bold mint/indigo highlights

This system 2024 redesign feels like somebody this system a Condé Nast magazine to a chiptune soundboard. The canvas is almost-black (`#131313`), the headlines are built from a brutally heavy display face (Space Grotesk) that runs up to 107px, and the...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #131313;
  --taste-surface: #2d2d2d;
  --taste-ink: #3860be;
  --taste-ink-muted: #949494;
  --taste-line: #309875;
  --taste-accent: #ffffff;
  --taste-jelly-mint: #3cffd0;
  --taste-verge-ultraviolet: #5200ff;
  --taste-focus-cyan: #1eaedb;
  --taste-purple-rule: #3d00bf;
  --taste-sans: 'Space Grotesk', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **Hero Wordmark / Display:** `Space Grotesk` — 107px / 6.69rem / w900 / lh 0.80
- **Secondary Display:** `Space Grotesk` — 90px / 5.63rem / w900 / lh 0.80
- **Tertiary Display:** `Space Grotesk` — 60px / 3.75rem / w900 / lh 0.80
- **Large Headline:** `Inter` — 34px / 2.13rem / w700 / lh 1.00
- **Heading Wide:** `Inter` — 32px / 2.00rem / w400 / lh 1.10
- **Heading Medium:** `Inter` — 24px / 1.50rem / w700 / lh 1.00

## Shapes, Elevation & Component Signature
- **1px inset underline** on active tabs/nav links (mint, black, or white depending on context)
- **Subtle `rgba(0, 0, 0, 0.33)` 1px ring** on stacked cards — the only effect that faintly resembles a shadow
- **Scale**: 1, 2, 4, 5, 6, 8, 9, 10, 12, 14, 15, 16, 20, 24, 25px.
- **Section padding**: 32–64px vertical between major feed sections. StoryStream items themselves are tighter — 12–16px gaps.
- Background: `#3cffd0` (Jelly Mint)

## Do & Avoid
- **Do** use `#131313` as the canvas for every view. There is no light mode.
- **Do** use Jelly Mint (`#3cffd0`) and Verge Ultraviolet (`#5200ff`) as hazard accents — buttons, borders, active states, and saturated color-block tiles.
- **Do** use Space Grotesk exclusively at 60px+ for hero headlines. Treat anything smaller as a bug.
- **Do** round everything: 20px for cards, 24px for feature cards, 30–40px for pill buttons.
- **Do** use PolySans Mono for UPPERCASE labels, timestamps, kickers, and button text. Lowercase mono doesn't exist here.
