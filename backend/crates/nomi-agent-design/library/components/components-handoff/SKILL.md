---
name: components-handoff
description: "How Sora hands an approved design to Koda via create_handoff: two-level primitive/composite structure, typed variants, raw-to-semantic tokens, 3-layer bring-it-to-life contract (showcases, web animations, micro-interactions), and Svelte 5 mapping."
license: "MIT / Apache-2.0 (adapted from shadcn-svelte, Atharvsinh-codez/REA-Web, and Nomi DS v4)"
source: "Nomi Design Library (Atharvsinh-codez/REA-Web, .claude/skills/better-design-system, .claude/skills/better-motion, .claude/skills/nomi-interface-craft)"
---
# Koda Design-System & Motion Handoff

Read alongside `starter-systems` before calling `create_handoff`. Document every page, token, component, operable widget, state, and motion contract faithfully as approved—never invent redesigns during handoff.

## 1. Two-Level Component Architecture (Primitives vs. Composites)
Organize components cleanly so Koda never guesses where code belongs:
- **Primitives** (`Button`, `Card`, `Input`, `Badge`, `Dialog`, `Sheet`, `Tabs`): product-agnostic building blocks named strictly for what they are (never `PricingCardPro` as a primitive). Every visual variation is a **closed typed prop** (`variant: "primary" | "secondary" | "ghost" | "destructive"`, `size: "sm" | "md" | "lg"`). External layout/placement comes from `className`; visual restyling comes from typed props.
- **Composites** (`BalanceCard`, `TransactionRow`, `CashierCart`, `OtpStepCard`): product-specific assemblies composed from primitives. Imports go one way (composites import primitives, never the reverse).
- **Name the mistake and replacement:** When a bespoke block must NOT use a generic primitive (e.g., *do not use bordered `Card` for transaction rows—use borderless hairline list rows*), state it explicitly.

## 2. Token Mapping (Raw Values -> Semantic Variables)
- Map every `.pen` `$color-*`, `$radius-*`, `$space-*`, and font variable cleanly to semantic Tailwind v4 / CSS custom properties (`--bg`, `--surface`, `--fg`, `--fg-muted`, `--border`, `--accent`, `--accent-fg`, `--success`, `--warning`, `--danger`).
- Preserve exact concentric radii (`outer = inner + padding`), `tabular-nums` on every metric/currency slot, `>= 44px` mobile hit areas, and SVG-only iconography (zero emoji).

## 3. REA-Web 3-Layer Bring-It-to-Life Handoff Contract
Always instruct Koda to settle the **static resting layout first**, then layer interactivity in this strict order so motion never masks geometry defects and the resting page remains unchanged:

1. **Layer 1 — Interactive Showcases (`interactive-showcases`):** Every section a visitor can operate (tabs, FAQ accordions, carousels, pricing toggles, comparison sliders, scripted product demos, disclosure menus, dialogs) is built as real accessible DOM (`role="tablist"`, `<button aria-expanded>`/`<details>`, scroll-snap carousel, `role="switch"`, `<input type="range">`, `<dialog>.showModal()`) backed by typed state arrays, tallest-state height reservation (`grid-area: 1 / 1` + `visibility: hidden; inert`, `0px` CLS), server-rendered first state, and pause controls on autoplay.
2. **Layer 2 — Web Animations (`design-system-and-motion`):** Load entrances, scroll reveals, sticky bar shifts, marquees, and counters follow the cheapest-tool ladder (CSS `@keyframes` -> shared `IntersectionObserver` -> `animation-timeline: view()` -> `rAF` -> `motion` -> GSAP only if explicitly required, user-approved, and licence-cleared; never in Nomi `kind: video`), stay visible without JS, fire once, stagger `30–80ms`, and end cleanly at the static resting layout.
3. **Layer 3 — Micro-interactions (`design-system-and-motion`):** Inventory every interactive element type into a Rest / Hover / Press / Focus-visible / Disabled state table (`Observed` / `Inferred` / `Default`). Use retargetable CSS transitions with named properties (never `transition: all`), gate hover behind `@media (hover: hover) and (pointer: fine)`, guarantee zero hover layout shift, and keep keyboard-triggered actions at `0ms` (zero animation).

## 4. Frequency-Based Motion Budget
Specify motion strictly by interaction frequency (never blanket transitions everywhere):
- **100+×/day** (keystrokes, keyboard shortcuts, command palette toggles, fast list navigation): **`0ms` — zero animation.** Instant response beats decoration.
- **10s/day** (pointer row hover, tab switches): fast color/opacity shift only (`100–150ms ease-out`).
- **Modals, sheets & step cards:** ease-out or bounded spring (`200–280ms`, exits `20–30%` shorter & smaller than enters), scaling from trigger origin (`0.96 -> 1`), press feedback `scale(0.97) 160ms`.
- **Rare milestone moments** (onboarding welcome, checkout success, first publish): measured staggered entrances (`30–80ms` stagger).
- **Interruption & reduced motion:** Verify animated transitions halfway and in reverse; restore choices, focus, and scroll position. Under `prefers-reduced-motion: reduce`, keep opacity/color feedback, drop translate/scale/loops, and freeze auto-advancing demos at a clear fixed state.

## 5. Accessibility & Form Notes
- Real `<form>` submission (keep cloned auth/checkout/payment forms inert unless an authorized backend is supplied), visible labels above fields, `>= 16px` mobile inputs, `autocomplete` + `inputmode` hints, validate on submit with `aria-invalid` + adjacent fix message, native focus trap on `<dialog>`/sheets, and `aria-current="step"` on multi-step flows.

## References (Read On Demand)
- `design-system-and-motion` (animation frequency budget, micro-interactions element inventory & state table, cheapest-tool web-animation ladder, multi-step flow patterns, bottom sheet drag physics, and mobile-native polish)
- `interactive-showcases` (real accessible DOM patterns for tabs, accordions, carousels, pricing toggles, comparison sliders, scripted demos, and dialogs; typed state arrays; tallest-state zero-CLS reservation; pause controls; and exit checks)
