# Taste Card: Nocturne Command
- **Archetype:** dark-technical | **Mode:** dark | **Density:** airy| **Vibe:** quiet, cinematic obsidian authority with warm bone contrast and Swiss typographic restraint
- **Best For:** Defense & national security platforms, critical infrastructure & aerospace companies, executive stealth launches, institutional trust landing pages

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #060708;
  --taste-surface: #0e1116;
  --taste-ribbon: rgba(246, 245, 241, 0.94);
  --taste-ribbon-solid: #f6f5f1;
  --taste-ribbon-ink: #0b0d10;
  --taste-ink: #f3f1ec;
  --taste-ink-nav: rgba(243, 241, 236, 0.85);
  --taste-ink-soft: rgba(243, 241, 236, 0.70);
  --taste-ink-muted: rgba(243, 241, 236, 0.52);
  --taste-line: rgba(255, 255, 255, 0.15);
  --taste-slate: #1c2633;
  --taste-accent: #5e3c24;
  --taste-sans: 'Inter', system-ui, sans-serif;
  --taste-mono: 'IBM Plex Mono', ui-monospace, monospace;
  --taste-radius: 0px;
  --taste-ease: cubic-bezier(0.4, 0, 0.2, 1);
  --taste-ease-reveal: cubic-bezier(0.22, 1, 0.36, 1);
}
```

## 5 Numeric Craft Rules
1. **Unbolded display authority:** Set the hero statement in regular `400` weight (`46px/1.15`, tracking `-0.02em`) centered inside a `560px` max-width measure in warm off-white `#f3f1ec`.
2. **Stark high-contrast ribbon polarity:** Dedicate `94%` of the viewport to obsidian `#060708` atmospheric depth, anchored at the very top by a single full-bleed warm bone announcement strip (`#f6f5f1 @94%` + `backdrop-filter: blur(24px) saturate(1.5)`) with `#0b0d10` ink.
3. **Luminance-stepped hierarchy without color accents:** Replace chromatic badges with four strict opacity tiers of `#f3f1ec`: `100%` hero display, `85%` header links (`16px`), `70%` uppercase monospace eyebrows (`10px`, `0.24em` tracking), and `50%` footer legal (`13px`).
4. **Three-layer atmospheric vignette:** Compose subdued slate (`#1c2633`, upper-left) and bronze (`#5e3c24`, lower-right) ambient light under an `88% × 70%` radial mask (`30%` clear → `78%` black) plus two top/bottom vertical gradients so text contrast stays effortless.
5. **Measured reveal choreography:** Use `clip-path: inset(0 0 100%)` to `-12%` paired with a `10px` upward settle over `800ms cubic-bezier(0.22, 1, 0.36, 1)`; keep interactive hovers quiet at `250ms` opacity/color shifts and `2px` diagonal arrow nudge.

## Typography & Open-License Swaps
- **Primary Sans:** `Inter` (`400` display/body/nav, `500` announcement emphasis) — open-license substitute for Swiss neo-grotesk commercial sans.
- **Technical Mono:** `IBM Plex Mono` (`400`) — strictly reserved for `10px` uppercase micro-labels spaced at `0.24em`.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
Build a locked `100vh` single-screen composition with zero scroll clutter:
1. Full-bleed `#060708` backdrop layered with blurred cool slate (`#1c2633`) and warm bronze (`#5e3c24`) radial light pools sealed beneath a radial + vertical dark vignette.
2. Edge-to-edge top announcement bar in `#f6f5f1` (`94%` opacity, `24px` backdrop blur) holding a single `15px` line and a `500`-weight `Read more ↗` action.
3. Sparse pinned header (`24px`–`48px` padding) with geometric wordmark left and `3` unboxed nav links right (`28px` gap).
4. Vertically centered `46px/400` sentence-case mission statement (`max-width: 560px`), followed by a `BACKED BY` `10px` mono eyebrow and `5` low-opacity monochrome institutional wordmarks (`44px` gap).
5. Whisper-quiet bottom legal/social bar (`13px`, `50%` opacity).

## Avoid
- Saturated neon or electric blue tech accents
- Heavy bold (`600–800`) display weights or uppercase hero headlines
- Rounded pill buttons, floating drop shadows, or multi-card feature grids above the fold
- Pure `#ffffff` harsh white text on `#000000` flat black (always warm `#f3f1ec` on `#060708`)
