# Taste Card: Mint Charcoal Editorial
- **Archetype:** light-editorial | **Mode:** light | **Density:** airy| **Vibe:** crisp white enterprise canvas anchored by charcoal headers and soft pastel mint actions
- **Best For:** B2B AI platforms, enterprise workflow software, operations tools, calm high-trust SaaS marketing and product UI

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f3fdf6;
  --taste-surface-warm: #f6f5ef;
  --taste-ink: #282828;
  --taste-ink-strong: #091010;
  --taste-ink-soft: #5f6363;
  --taste-ink-inv: #fefdfc;
  --taste-line: #f3f3f3;
  --taste-line-warm: #f0efe6;
  --taste-line-input: #c2c6c6;
  --taste-accent: #e2f9e7;
  --taste-accent-hover: #c9f1d3;
  --taste-display: 'Radio Canada', sans-serif;
  --taste-sans: 'Inter', sans-serif;
  --taste-radius: 8px;
  --taste-pill: 120px;
  --taste-ease: cubic-bezier(0.4, 0, 0.2, 1);
}
```

## 5 Numeric Craft Rules
1. Display type uses `Radio Canada` `500` at `64px/1.10` (hero) and `48px/1.10` (sections), tightening to `-0.02em` on `32px` and `24px` subheads; body stays `Inter` `400` at `16px/1.50`–`18px/1.50`.
2. Colour hierarchy is ~78% pure `#ffffff` ground, ~14% charcoal `#282828` (top bars, card caps, dark scrims, headlines), ~4% soft mint `#e2f9e7` / `#f3fdf6` reserved exclusively for primary actions and active micro-chips.
3. Section vertical cadence sits at `120px` between major sections (`80px` inner blocks, `24px` card padding) inside a `1440px` max-width frame.
4. All containers stay strictly flat with `1px solid #f3f3f3` or `#f0efe6` hairlines, `8px` radii on buttons/cards, `120px` pill eyebrows, and zero drop shadows.
5. Motion is disciplined: `250ms ease` for colour and surface transitions, `200ms cubic-bezier(0.4, 0, 0.2, 1)` for opacity/transform shifts, and `15s linear infinite` horizontal partner marquees with white fade masks.

## Typography & Open-License Swaps
- **Display:** `Radio Canada` (`400`, `500`, `600`) — Google Fonts, open license.
- **UI & Body:** `Inter` (`400`, `500`, `600`) — Google Fonts, open license.
- **Swaps:** None required; both primary families load directly from Google Fonts.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Stack a `40px` `#282828` announcement ribbon directly above a `64px` `#ffffff` navigation bar carrying a `#091010` right CTA (`8px` radius).
2. Inset a full-width dark-vignetted architectural hero card (`4px`–`8px` corners) with dual vertical scrims (`rgba(40,40,40,0.80)` top and `rgba(40,40,40,0.90)` bottom) so white centered `Radio Canada` `64px` display type reads with effortless contrast.
3. Pair a `#e2f9e7` mint primary CTA (`#282828` `600` ink) with an `inset 1px #fefdfc` outline secondary button, anchored by monochrome partner logos along the lower scrim.
4. Follow below the fold with centered pill eyebrows (`12px` uppercase, `1px solid #f0efe6`) and charcoal-capped (`#282828` top bar) flat stage dossier cards split 50/50 between editorial copy and mint-accented UI previews.

## Avoid
- Drop shadows or floating glassmorphic blur cards on light sections
- Heavy `700`–`800` display weights or cramped negative tracking on `64px` headlines
- Saturated neon greens, gradients on buttons, or oversized `20px+` card radii
- Left-aligned hero compositions without the framing white perimeter
