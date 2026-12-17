# Taste Card: Warm Bauhaus Grid
- **Archetype:** swiss-grid | **Mode:** light | **Density:** airy| **Vibe:** Warm cream paper, bold black-and-cobalt display typography, thick 3px ink pill controls, and playful Bauhaus vector geometry with zero shadows.
- **Best For:** Developer infrastructure consultancies, B2B platform studios, engineering agencies, technical editorial landing pages, and human-forward cloud services.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fff9f0;
  --taste-surface: #ffffff;
  --taste-ink: #000609;
  --taste-ink-soft: #4e4a44;
  --taste-line: #bab1a3;
  --taste-border: #000609;
  --taste-accent: #0a65db;
  --taste-vermilion: #f5451b;
  --taste-yellow: #ffd014;
  --taste-pink: #f6b8d0;
  --taste-display: 'Plus Jakarta Sans', system-ui, sans-serif;
  --taste-sans: 'DM Sans', system-ui, sans-serif;
  --taste-radius: 9999px;
  --taste-ease: cubic-bezier(.2, .8, .2, 1);
}
```

## 5 Numeric Craft Rules
1. **Two-Tone Display Scale:** Set hero display headings in `700` weight at `116px/1.03` (`+0.009em` tracking), section H2s at `80px/1.10`, and feature H3s at `52px/1.23` (`+0.019em`), stacking line 1 in `#000609` and line 2 in `#0a65db`.
2. **Tri-Tone UI + 3 Art Primaries:** Keep `#fff9f0` warm cream across ~78% of the canvas with `#000609` ink and `#0a65db` cobalt driving all UI chrome; reserve `#f5451b`, `#ffd014`, and `#f6b8d0` strictly for flat Bauhaus vector artwork.
3. **3px Flat Pill Controls:** Style buttons as transparent `9999px` pills with `3px solid #000609` borders, `0px` box-shadow, and `18px/1.00` bold labels; style header text actions with a `10px` cobalt right-triangle and a `2px` `#0a65db` underline on hover.
4. **Airy 50/50 Prose Rhythm:** Set body prose generously at `18px/1.78` (`22px/1.82` hero lead) inside a ~44% text column, alternating left/right 50/50 against geometric SVG compositions.
5. **Generous Print Margins & Quiet Motion:** Hold `120px` top/bottom section padding and `44px` top header offset; limit motion to crisp `180ms cubic-bezier(.2, .8, .2, 1)` fill, color, or `3px` triangle nudges with zero bounce.

## Typography & Open-License Swaps
- **Display (`Plus Jakarta Sans` 700, 800):** Open-license swap for licensed geometric neo-grotesk display faces; delivers muscular headlines with friendly circular bowls and slight positive tracking (`+0.01em`).
- **Body & UI (`DM Sans` 400, 500, 700):** Open-license swap for clean neo-grotesk text faces; stays crisp and unhurried at large `18px–22px` sizes with generous `1.78–1.82` leading.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Anchor the viewport on `#fff9f0` warm cream paper with a `3px`-bar hamburger icon top-left, a vertical rotated (`writing-mode: vertical-rl`) emblem + uppercase tracked wordmark in a narrow `36px` left rail, and a bold `18px` action link + `#0a65db` right-triangle top-right.
2. Build an asymmetric two-column hero: left ~48% holds a stacked two-tone headline (black top line, cobalt bottom line) plus a 3–4 line `22px/1.82` lead paragraph; right ~48% holds a crisp `3×3` square Bauhaus SVG mosaic combining `1px` black radial sunbursts, a vermilion circle, a `4×8` black checkerboard, a cobalt square framing a tilted geometric eye, a yellow dome, and right-triangle tiles.
3. Below the fold, alternate `50/50` rows pairing `1px` black zig-zag wireframe + flat color ribbon SVGs with `52px` headings, `18px/1.78` prose, and `3px solid #000609` pill buttons.

## Avoid
- Drop shadows, soft glows, glassmorphism, or linear gradients.
- Pure `#ffffff` page backgrounds or boxed/rounded card containers around text sections.
- Tight body line-height (`<1.5`) or small `13px–14px` body copy.
- Leaking vermilion, yellow, or pink art accents into body text or navigation chrome.
