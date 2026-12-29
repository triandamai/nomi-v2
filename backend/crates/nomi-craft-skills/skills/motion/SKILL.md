---
name: motion
audience: both
delivery: always
description: "Restrained UI motion: when to animate, exact durations, easing curves, scale origins, press feedback and reduced motion."
license: MIT
source: Nomi
---

# Motion

Animate only when movement clarifies cause, state or spatial direction. Skipping an animation is better than slowing down a frequent action.

## Decide whether to animate
- High-frequency controls (typing, table row hover, POS item taps, tab content switches, command/context menus) respond instantly or with `<= 150ms` `opacity` / `background-color` transition.
- Reserve entrance motion for infrequent moments (dialogs, drawers, toasts, first-load success/empty states).
- Never make motion the sole indicator of a state change; always leave a clear static color, icon or label behind.
- Use CSS transitions (or interruptible springs) for interactive UI so reversals retarget cleanly mid-flight; reserve `@keyframes` for one-shot sequences or spinners.

## Exact timings, curves and distances
- Durations scale with surface size:
  - Tooltips & small popovers: `150ms` enter, `100-120ms` exit
  - Dropdowns & menus: `200-250ms` enter, `150ms` exit
  - Modals, drawers & sheets: `300-400ms` enter, `200ms` exit
- Use `ease-out` (`cubic-bezier(0.2, 0, 0, 1)`) for enters, exits and state changes; `linear` only for continuous spinners. Avoid bouncy springs (`bounce: 0`).
- Scale gently from the trigger (`transform-origin` toward the opener): popovers from `0.96`, modals/panels from `0.98`, exits to `0.99`.
- Keep travel distances short: `4px` text swaps, `8-16px` popovers/menus, full slide only for edge drawers/sheets.
- Tactile button press: `active:scale-[0.96]` over `150ms ease-out` (never on disabled buttons).
- Animate GPU-friendly properties only (`transform`, `opacity`); never animate `width`, `height`, `top`, `left` or `transition: all`.
- Wrap movement/scale animations in `@media (prefers-reduced-motion: no-preference)`.
