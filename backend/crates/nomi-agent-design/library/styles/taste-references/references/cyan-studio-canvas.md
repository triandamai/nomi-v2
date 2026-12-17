# Taste Card: Cyan Studio Canvas
- **Archetype:** soft-consumer | **Mode:** light | **Density:** airy| **Vibe:** geometric-sans
- **Best For:** Design/prototyping tools, collaborative SaaS landing pages, approachable consumer-pro web apps, onboarding modals

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f5f7fa;
  --taste-ink: #222d39;
  --taste-ink-strong: #0c1014;
  --taste-ink-soft: #8792a1;
  --taste-ink-body: #3e4854;
  --taste-line: #f0f2f6;
  --taste-border: #d5dce3;
  --taste-accent: #1fb6ff;
  --taste-accent-soft: #7bd6ff;
  --taste-banner: #ad6edd;
  --taste-sans: "DM Sans", -apple-system, BlinkMacSystemFont, sans-serif;
  --taste-radius: 25px;
  --taste-radius-card: 15px;
  --taste-ease: linear;
}
```

## 5 Numeric Craft Rules
1. Display headlines use `DM Sans` weight `500` at `46px/1.30` (`-0.022em` tracking) and `36px/1.30` (`-0.028em`); never reach for heavy `700+` bold weights.
2. Pure `#ffffff` ground carries `#222d39` slate ink (~62% white breathing room), reserving `#1fb6ff` electric cyan strictly for primary pills, active tabs, and UI focus signals.
3. Full-pill `25px` radius CTAs (`50px` hero height, `40px` nav height) pair with crisp `1px inset #d5dce3` secondary pills instead of filled grey buttons.
4. Hero splits ~42% left copy column and ~58% right floating UI canvas backed by an offset sky-blue slab (`#7bd6ff`) and cyan dot grid; major sections breathe `80–120px` apart on a `20px` base rhythm.
5. Micro-interactions snap cleanly with `0.15s linear` hover transitions and `0.5s ease` opacity reveals—zero bouncy spring physics or heavy dark elevation shadows.

## Typography & Open-License Swaps
- **Primary Sans:** `DM Sans` (`400`, `500`, `600`) — open-license swap for proprietary Graphik, retaining friendly geometric counters and balanced medium-weight display poise.
- **Scale:** H1 `46px` (500) · H2 `36px` (500) · Subhead `25px` (500) · Lead `17px/1.60` (400) · Body/Nav `15px` (400–500) · Banner pill `11px` (500).

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Stack a slim `#ad6edd` orchid announcement bar (`11px` translucent `30%` white-bordered pill) above a pure white navigation bar with a `#1fb6ff` rounded pill CTA.
2. Build an asymmetric two-column hero (`max-width: 1320px`): left column holds a 3-line `46px` medium headline, `17px` body copy, and two `50px` pill buttons (solid cyan + `1px #d5dce3` outline).
3. On the right, float a crisp light-grey product workspace frame (tool rail + mobile artboard + property inspector) over an offset `#7bd6ff` cyan rectangle and subtle dot-matrix pattern, accented by circular collaborator avatars and tiny colored speech bubbles (`#3867ff`, `#ffc82c`, `#b445f2`).

## Avoid
Heavy `700–900` headline weights, dark-mode hero slabs, muddy multi-stop gradients, boxy `4px` buttons, dense multi-column text grids, and heavy drop shadows.
