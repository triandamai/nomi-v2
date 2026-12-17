# Taste Card: Cobalt Pill Stage
- **Archetype:** soft-consumer | **Mode:** light | **Density:** airy| **Vibe:** geometric-sans
- **Best For:** Collaborative SaaS landing pages, video/messaging tools, consumer productivity apps, onboarding modals, and bright pitch decks.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #e9f2fe;
  --taste-surface-hover: #cfe1fd;
  --taste-ink: #101214;
  --taste-ink-soft: #505258;
  --taste-line: #dddee1;
  --taste-accent: #1868db;
  --taste-accent-hover: #1558bc;
  --taste-deep: #123263;
  --taste-orchid: #bf63f3;
  --taste-orchid-soft: #f8eefe;
  --taste-display: 'Plus Jakarta Sans', system-ui, sans-serif;
  --taste-sans: 'DM Sans', system-ui, sans-serif;
  --taste-radius: 42px;
  --taste-radius-lg: 69px;
  --taste-radius-pill: 9999px;
  --taste-shadow: 0 2px 6px rgba(0,0,0,.04), 0 5px 18px rgba(0,0,0,.06), 0 24px 83px rgba(0,0,0,.10);
  --taste-ease: cubic-bezier(0.4, 0, 0.2, 1);
}
```

## 5 Numeric Craft Rules
1. **Display type:** Set bold `Plus Jakarta Sans` 700 at `62–64px` with ultra-tight `1.03` line-height and `0em` tracking, centered over generous white margins.
2. **Color ratio:** Maintain `62%` pure `#ffffff` ground, `22%` `#e9f2fe` skywash pills/bands, `10%` `#1868db` cobalt focal actions, and `6%` `#101214` ink; accent sections sparingly with `#f8eefe`, `#fff5d4`, or `#efffd6`.
3. **Extreme radius hierarchy:** Use `9999px` full pills for all primary/secondary buttons, `42px` rounded frames for hero media stages, and `36–69px` cushioned corners for feature containers.
4. **Borderless diffuse elevation:** Float hero media and dialogs with 3-layer soft shadows reaching `83px` blur at `10%` black opacity; keep strokes absent or `1px` max.
5. **Snappy UI + looping vignettes:** Keep hover color shifts at `150ms cubic-bezier(0.4, 0, 0.2, 1)`, recording dots pulsing at `1.8s`, and product chat-unfurl previews looping cleanly over `6s`.

## Typography & Open-License Swaps
- **Display (`Plus Jakarta Sans` 700):** Warm geometric curves with sturdy bold weight for hero headlines (`62px`), section headers (`44px`), and large customer quotes (`25px`).
- **Body & UI (`DM Sans` 400 / 500 / 700):** High legibility at `18–26px` (`1.52–1.65` line-height) for leads and body copy, with `700` weight reserved for pill CTA labels (`15px`).
- Replaces proprietary geometric brand display/text faces cleanly with zero licensing friction.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Anchor the top viewport with a full-bleed `#1868db` cobalt announcement ribbon (`10px` vertical padding) above an airy `#ffffff` header pairing a cobalt rounded-square mark with right-aligned cobalt + `#e9f2fe` skywash pill buttons.
2. Center a bold 1–2 line hero headline (`52–64px`, `1.05` leading), a 2-line subheadline (`20–26px`, `580px` max-width), and a twin pill CTA row (`#1868db` primary + `#e9f2fe` icon secondary).
3. Float a centered `16:9` media stage below with `42px` border-radius and the 3-layer `83px`-blur shadow, crowned by a centered `68px` circular `#1868db` play button and a stacked dark `#101214` playback-speed/duration badge directly beneath it.

## Avoid
- Sharp `0–6px` corners or heavy `1–2px` dark borders around cards.
- Dark-mode default grounds or multi-stop neon gradients behind hero typography.
- Cramped body line-heights under `1.5` or uppercase tracking on main headlines.
