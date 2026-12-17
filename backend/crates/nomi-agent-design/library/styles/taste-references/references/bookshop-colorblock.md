# Taste Card: Bookshop Colorblock
- **Archetype:** bold-color | **Mode:** hybrid | **Density:** balanced| **Vibe:** mixed-serif-sans
- **Best For:** Cultural consumer apps, reading/media communities, editorial lifestyle products, warm habit trackers, and vibrant storytelling landing pages.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f7f4ee;
  --taste-surface: #ffffff;
  --taste-forest: #064c37;
  --taste-cerulean: #43a1d7;
  --taste-ink: #161015;
  --taste-ink-plum: #292229;
  --taste-ink-soft: #3f383d;
  --taste-muted: #847f7c;
  --taste-line: #ededed;
  --taste-accent: #f35c1a;
  --taste-gold: #f7c92a;
  --taste-serif: 'Newsreader', Georgia, serif;
  --taste-sans: 'Inter', system-ui, sans-serif;
  --taste-radius: 24px;
  --taste-radius-card: 12px;
  --taste-radius-pill: 60px;
  --taste-ease: cubic-bezier(0.65, 0, 0.35, 1);
}
```

## 5 Numeric Craft Rules
1. Display serif: Newsreader 500 at 72px/0.86 to 80px/0.94, 0em tracking, sentence case.
2. UI sans: Inter 600 with tight -0.018em to -0.042em tracking; lead body 20px/1.50 in weight 400.
3. Full-bleed color bands (#064c37 forest green, #43a1d7 cerulean blue) paired with #f7f4ee warm paper showcases.
4. Full-pill 60px buttons; 12px cover/media cards; 24px to 48px radii on elevated warm paper containers.
5. Motion: 200ms ease border/background/color transitions on controls; 600ms cubic-bezier(0.65, 0, 0.35, 1) section fade-ins.

## Typography & Open-License Swaps
- **Display Serif:** `Newsreader` (optical size 72, weight 500) replaces licensed literary display serifs. Keep line-height ultra-tight (`0.86–0.94`) and tracking at `0em` so headlines feel like classic hardcover jackets.
- **UI & Body Sans:** `Inter` (weights 400, 500, 600, 700). Tighten subheadings (`24px–30px` at `-0.033em` to `-0.042em`) and pill labels (`14px` 600 at `-0.018em`).

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
- Build a full-bleed `#064c37` deep forest green hero band backed by subtle oversized dark-green arch silhouettes (`#043f2d`).
- Place a left-aligned editorial column (approx. 45–50% width): tight 2-line `Newsreader` 500 serif headline in `#f7f4ee`, concise `Inter` 500 deck, and a single `#f7f4ee` `60px`-radius pill CTA with `#161015` ink.
- Balance the right half with a joyful flat-vector editorial character illustration using warm tangerine (`#f35c1a`), marigold (`#f7c92a`), and cobalt accents.
- Anchor the bottom edge with a dense horizontal ribbon of `12px`-radius illustrated media/book covers, transitioning cleanly into a full-bleed `#43a1d7` cerulean band holding `32px–48px` rounded `#f7f4ee` paper product cards.

## Avoid
- Cold `#ffffff` full-page backgrounds, neon gradients, uppercase display serifs, sharp 0px buttons, overly loose display leading (>1.1), or heavy drop shadows on flat cards.
