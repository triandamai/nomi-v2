# Taste Card: Scholarly Serif & Indigo
- **Archetype:** light-editorial | **Mode:** light | **Density:** airy| **Vibe:** Warm academic credibility balanced with upbeat startup clarity, bold editorial serifs, electric indigo CTAs, and crisp ink-outlined micro-cards.
- **Best For:** EdTech platforms, mentorship marketplaces, career accelerators, cohort learning products, talent networks, and two-sided service landings.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f6f6f6;
  --taste-plum: #2f0d59;
  --taste-tint-lavender: #efeeff;
  --taste-tint-cream: #fcf6f0;
  --taste-tint-mint: #ebf7f5;
  --taste-ink: #222222;
  --taste-ink-soft: #484848;
  --taste-line: #e4e5e6;
  --taste-accent: #513dff;
  --taste-star: #f38b4a;
  --taste-serif: 'IBM Plex Serif', Georgia, serif;
  --taste-sans: 'DM Sans', system-ui, sans-serif;
  --taste-radius: 16px;
}
```

## 5 Numeric Craft Rules
1. **Display typography:** Set `IBM Plex Serif 600` at `72px/1.11` (hero), `64px/1.06` (`-0.009em`), and `40px/1.10` (banner cards), always sentence case—never light weights.
2. **Body & UI contrast:** Pair `DM Sans 400/500` at `16px/1.50` and `20px/1.50` in `#484848` against `#222222` headlines and `1px` card outlines.
3. **Surface cadence:** Keep ~62% pure `#ffffff` ground, breaking rhythm with `24px`-radius `#2f0d59` deep plum showcase blocks and offset `#efeeff`/`#fcf6f0` pastel backplates.
4. **Action geometry:** Reserve solid `#513dff` electric indigo strictly for primary CTAs (`16px` hero radius, `12px` nav radius, `150ms linear` hover), often paired as equal-weight twin audience buttons.
5. **Offset badge signature:** Anchor human portraits inside a `1232px` grid with white `10px`-radius rating badges framed by a double-stacked `1px solid #222222` offset border (`-4px, +4px`).

## Typography & Open-License Swaps
- **Display:** `IBM Plex Serif` (`600` weight) — open-license Google Font, used natively.
- **UI & Body:** `DM Sans` (`400`, `500`, `600`) — open-license geometric grotesque swap replacing proprietary `Circular Book/Medium`, preserving round bowls and approachable legibility.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. **Centered Editorial Hero + Staggered Triptych:** Stack a `72px` centered `IBM Plex Serif 600` headline, a `20–28px` lead paragraph, and twin equal-width `#513dff` (`16px` radius) buttons for two user paths. Below, arrange three `20px`-radius portrait frames with the middle card lowered `38px`, each backed by an offset pastel rectangle/rotated diamond (`#ebf7f5`, `#fcf6f0`, `#efeeff`) and overlapped bottom-right by a crisp double-bordered `1px #222222` white name/rating badge (`#f38b4a` star).
2. **Deep Plum Showcase Island:** Follow light bands with a `24px`-radius `#2f0d59` container holding white left-aligned `IBM Plex Serif 600` copy and a honeycomb cluster of hexagonal portrait tiles (`clip-path` hexagons) filled with lilac-to-rose gradients.

## Avoid
- Soft blurred drop shadows on profile badges (rely strictly on crisp `1px #222222` offset outlines).
- Thin serif weights (`300`/`400`), all-caps navigation labels, multi-accent button rainbows, or cramped vertical rhythm below `80px` between major sections.
