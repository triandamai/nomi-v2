# Taste Card: Cobalt Schematic
- **Archetype:** bento-product | **Mode:** light | **Density:** airy| **Vibe:** geometric-sans
- **Best For:** No-code AI/data tools, workflow automation SaaS, friendly B2B developer platforms, interactive product onboarding

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f3f5fc;
  --taste-ink: #262626;
  --taste-ink-soft: #3e343f;
  --taste-ink-muted: rgba(62, 52, 63, 0.56);
  --taste-line: #ebebeb;
  --taste-accent: #267dff;
  --taste-accent-dark: #1462d7;
  --taste-violet: #9867ff;
  --taste-green: #00d085;
  --taste-yellow: #f4e82f;
  --taste-sans: 'Epilogue', system-ui, sans-serif;
  --taste-radius: 10px;
  --taste-radius-sm: 4px;
  --taste-ease: ease;
}
```

## 5 Numeric Craft Rules
1. Display typography uses **Epilogue 500** at `64px/1.04` (H1), `48px/1.00` (H2), and `32px/1.03` (H3) with tight `-0.04em` tracking and sentence case in `#262626`.
2. Page rhythm alternates ~55% pure white (`#ffffff`) and ~35% soft ice-blue (`#f3f5fc`) containers inside a `1110px` max-width canvas with generous `36px–44px` internal padding.
3. Primary CTAs use `#267dff` (`#1462d7` hover) with `700` weight text at `10px` radius (`4px` in compact navbars); secondary buttons use `#ffffff` with `1px #ebebeb` borders that fill `#ebebeb` on hover.
4. Schematic showcase frames combine a crisp `2px #3e343f` border, a hard `3px 3px 0 1px #9867ff` offset shadow, `14px–18px` tilted geometric pins (`#f4e82f` yellow / `#267dff` cobalt), and `1px` vertical ruler ticks beneath.
5. Transitions stay snappy at `200ms ease` across `background-color`, `color`, and `border-color` with zero blurred drop shadows.

## Typography & Open-License Swaps
- **Primary & Only Family:** `Epilogue` (`400`, `500`, `600`, `700`) — natively open-license on Google Fonts; no swap required.
- Body sits at `16px/1.50` (`#3e343f`) and hero leads at `20px/1.35` with `0` letter-spacing to contrast the tightly tracked `-0.04em` medium headings.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. **Airy Centered Hero:** Stack a minimal line-art schematic pipeline SVG (`#3e343f` strokes + `#267dff`/`#9867ff` micro fills) above a centered `64px` Epilogue 500 headline, a 2-line `20px` `#3e343f` lead, and a paired `10px`-radius primary (`#267dff`) + secondary (`#ffffff`/`#ebebeb`) button row.
2. **Ice-Blue Offset-Shadow Stage:** Place a rounded (`10px`) `#f3f5fc` split container below the hero. On the left, build a crisp white UI/video frame with `2px solid #3e343f` border + hard `#9867ff` offset shadow, pin two rotated `16px` squares (`#f4e82f`, `#267dff`) onto its edges, and add a row of wave-height vertical tick lines underneath. On the right, pair a `#00d085` circular avatar with a `36px–40px` `-0.04em` heading and concise body copy.

## Avoid
- Soft blurred elevation shadows, dark mode surfaces, serif display faces, all-caps headings, or decorative gradients.
