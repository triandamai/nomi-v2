# Taste Card: Cobalt Gloss Studio
- **Archetype:** bento-product | **Mode:** light | **Density:** airy| **Vibe:** geometric-sans
- **Best For:** AI creator tools, video/audio web editors, consumer-pro SaaS landing pages, product feature showcases

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f7f7;
  --taste-banner: #0b0b0f;
  --taste-ink: #111827;
  --taste-ink-soft: #4b5563;
  --taste-line: #e5e7eb;
  --taste-accent: #335cff;
  --taste-accent-hover: #3860ff;
  --taste-accent-ring: #5b7cff;
  --taste-accent-tint: rgba(51, 92, 255, 0.05);
  --taste-sans: 'Inter', system-ui, sans-serif;
  --taste-radius: 16px;
  --taste-ease: cubic-bezier(0.4, 0, 0.2, 1);
}
```

## 5 Numeric Craft Rules
1. Display type uses Inter 600 at 60px/1.00 with -0.025em tracking, centered with a `#335cff` accent phrase.
2. Page canvas stays 78% `#ffffff` ground and `#f7f7f7` bento cards; `#335cff` is strictly reserved for CTAs, eyebrows, and playheads.
3. Primary pill CTAs combine `9999px` radius, a `rgba(255,255,255,0.37)` top-down sheen, `1px #5b7cff` ring, and `0 12px 32px -10px rgba(51,92,255,0.6)` glow.
4. Centered hero copy stays within 54% of the 1280px container above 5 staggered 9:16 vertical media cards with the center card elevated 36px higher.
5. Sections breathe with 96–128px vertical rhythm, 16px outer bento card radii, 12px inner UI preview frames, and 150ms `cubic-bezier(0.4, 0, 0.2, 1)` transitions.

## Typography & Open-License Swaps
- **Single-family system:** `Inter` (`400`, `500`, `600`, `700`) via Google Fonts with `font-variant-numeric: tabular-nums` for timers and metrics.
- **Hierarchy:** 60px/1.00 600 section headings, 28px/1.14 600 card titles, 21px/1.48 400 lead paragraphs, 16px/1.56 400 body (`#4b5563`), and 14px/1.43 500 blue eyebrows (`#335cff`).

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Anchor the viewport with a slim `#0b0b0f` top announcement bar featuring a `#335cff` uppercase pill badge and a `#ffffff` pill CTA.
2. Follow with an airy white header and a centered hero stack: 4 overlapping 24px circular avatars with `2px #ffffff` rings, a two-line 60px semibold headline with one blue `#335cff` phrase, concise two-line `#4b5563` body copy, and one oversized glossy cobalt pill CTA.
3. Ground the hero bottom edge with a 5-column row of rounded `16px` vertical 9:16 preview frames where the center frame rises 36px above its neighbors, then transition into `#f7f7f7` bento feature cards containing crisp white-bordered mini product UI stages.

## Avoid
- Dark full-page backgrounds, sharp `0px` rectangular buttons, serif display typography, multi-color gradient noise, or heavy drop shadows on neutral `#f7f7f7` bento cards.
