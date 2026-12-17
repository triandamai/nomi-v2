---
name: components-handoff
description: "How Sora hands an approved design to Koda via create_handoff: two-level primitive/composite structure, typed variants, raw-to-semantic tokens, frequency-based motion budget, and Svelte 5 / shadcn-svelte mapping."
license: "MIT / Apache-2.0 (adapted from shadcn-svelte and Nomi DS v4 better-design-system + better-motion)"
source: "Nomi Design Library (.claude/skills/better-design-system, .claude/skills/better-motion, .claude/skills/nomi-interface-craft)"
---
# Koda Design-System & Motion Handoff

Read alongside `starter-systems` before calling `create_handoff`. Document every page, token, component, state, and motion contract faithfully as approved — never invent redesigns during handoff.

## 1. Two-Level Component Architecture (Primitives vs. Composites)
Organize components cleanly so Koda never guesses where code belongs:
- **Primitives** (`Button`, `Card`, `Input`, `Badge`, `Dialog`, `Sheet`, `Tabs`): product-agnostic building blocks named strictly for what they are (never `PricingCardPro` as a primitive). Every visual variation is a **closed typed prop** (`variant: "primary" | "secondary" | "ghost" | "destructive"`, `size: "sm" | "md" | "lg"`). External layout/placement comes from `className`; visual restyling comes from typed props.
- **Composites** (`BalanceCard`, `TransactionRow`, `CashierCart`, `OtpStepCard`): product-specific assemblies composed from primitives. Imports go one way (composites import primitives, never the reverse).
- **Name the mistake and replacement:** When a bespoke block must NOT use a generic primitive (e.g., *do not use bordered `Card` for transaction rows — use borderless hairline list rows*), state it explicitly.

## 2. Token Mapping (Raw Values -> Semantic Variables)
- Map every `.pen` `$color-*`, `$radius-*`, `$space-*`, and font variable cleanly to semantic Tailwind v4 / CSS custom properties (`--bg`, `--surface`, `--fg`, `--fg-muted`, `--border`, `--accent`, `--accent-fg`, `--success`, `--warning`, `--danger`).
- Preserve exact concentric radii (`outer = inner + padding`), `tabular-nums` on every metric/currency slot, and `>= 44px` mobile hit areas.

## 3. Frequency-Based Motion Contract for Koda
Specify motion strictly by how often a person sees the interaction (never blanket transitions everywhere):
- **Seen dozens of times a day** (row hover, tabs, keystrokes, frequent app menus): **instant** or fast color/opacity shift (`120-160ms ease-out`). Never animate frequent menus on open; a tiny fast close is optional.
- **Modals, sheets & step cards:** ease-out or no-bounce spring (`200-280ms`, exits shorter & smaller than enters), scaling from trigger origin (`0.96 -> 1`), press feedback `scale(0.96-0.97)`.
- **Rare milestone moments** (onboarding welcome, checkout success, first publish): allow expressive staggered entrances (`60-100ms` stagger).
- **Interruptible & reduced-motion safe:** Interactive toggles use reversible CSS transitions or Svelte `Spring`/`Tween` (never fixed `@keyframes`). Animate only `transform`, `opacity`, `filter`, `clip-path`, or measured height (never `left`/`top` or `transition: all`). Under `prefers-reduced-motion: reduce`, keep opacity/color shifts and drop translate/scale/loops.

## 4. Accessibility & Form Notes
- Real `<form>` submission, visible labels above fields, `>= 16px` mobile inputs, `autocomplete` + `inputmode` hints, validate on submit with `aria-invalid` + adjacent fix message, focus trap on dialogs/sheets, and `aria-current="step"` on multi-step flows.

## References (Read On Demand)
- `design-system-and-motion` (detailed exact motion timings, multi-step flow patterns, bottom sheet drag physics, and Svelte 5 implementation cues for Koda)
