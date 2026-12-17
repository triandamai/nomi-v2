# Taste Card: Cobalt Native Utility
- **Archetype:** bento-product | **Mode:** hybrid | **Density:** airy| **Vibe:** geometric-sans
- **Best For:** desktop developer utilities, native productivity apps, SaaS product launches, changelog announcements, interactive tool showcases

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f7f9fc;
  --taste-obsidian: #0f0f12;
  --taste-ink: #161618;
  --taste-ink-soft: rgba(22, 22, 24, 0.64);
  --taste-line: rgba(22, 22, 24, 0.08);
  --taste-accent: #0d44e8;
  --taste-accent-bright: #174ef2;
  --taste-accent-glow: rgba(66, 174, 247, 0.48);
  --taste-sans: 'Plus Jakarta Sans', system-ui, -apple-system, sans-serif;
  --taste-mono: 'Source Code Pro', ui-monospace, monospace;
  --taste-radius: 20px;
  --taste-radius-btn: 14px;
  --taste-ease: cubic-bezier(0.2, 0.8, 0.2, 1);
}
```

## 5 Numeric Craft Rules
1. Display H1 uses `60px/1.20` weight `600`, tracking `-0.033em`, with a horizontal text gradient holding `#161618` through `60%` and fading into `#174ef2` at `100%`.
2. Pure `#ffffff` ground (`~54–58%` visual share) alternates with `#0f0f12` obsidian sections (`~31–37%`), reserving `#0d44e8` cobalt (`~2–4%`) strictly for primary CTAs and headline tails.
3. Primary buttons use a `14px` radius (`40px` pill in top nav), `#0d44e8` fill, and a signature top cyan inner glow (`inset 0 6px 14px rgba(66, 174, 247, 0.48)`) paired with a crisp `0 2px 6px -1px rgba(4, 24, 85, 0.28)` drop shadow.
4. Elevated cards use `20px` corners with a 4-layer ambient shadow stack (`0 7px 20px`, `0 29px 33px`, `0 22px 30px` at 2–5% opacity) plus a `1px` `rgba(22, 22, 24, 0.06)` hairline ring.
5. Feature split sections pair a `40%` left editorial column (`40px/1.20` semibold H2, `18px/1.67` body at `64%` ink) beside a `56%` `20px`-rounded atmospheric blue canvas framing floating app windows.

## Typography & Open-License Swaps
- **Primary UI & Display:** `Plus Jakarta Sans` (weights `400`, `500`, `600`) — open-license swap for geometric-humanist variable sans; keep headings tight (`-0.033em` to `-0.05em`) and body airy (`18px/1.67` or `15px/1.60`).
- **Technical Mono:** `Source Code Pro` (`500`) — used sparingly for keyboard shortcuts, pixel specs, and status readouts.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Lay a pure `#ffffff` canvas with a subtle centered pale sky radial wash (`rgba(209, 230, 255, 0.42)`) behind the top hero.
2. Center a `40px`-radius `#0f0f12` announcement pill with a subtle cobalt outer halo (`0 0 12px rgba(13, 108, 232, 0.28)`).
3. Set a bold two-line display headline clipped to `linear-gradient(90deg, #161618 0%, #161618 58%, #174ef2 100%)`.
4. Pair a glossy cobalt `14px`-radius primary CTA beside a white hairline-ring secondary button (`0 0 0 1px rgba(22, 22, 24, 0.16)`).
5. Anchor the fold with a 2-column bento row (`~58%` dark-framed interactive app preview + `~40%` elevated white quote card) followed by a slow edge-faded logo marquee (`linear-gradient` white masks at both edges).

## Avoid
Heavy flat black shadows, multi-hue rainbow gradients, sharp `0px` corners, decorative borders thicker than `1px`, dense wall-of-text hero copy, and overusing cobalt outside primary actions.
