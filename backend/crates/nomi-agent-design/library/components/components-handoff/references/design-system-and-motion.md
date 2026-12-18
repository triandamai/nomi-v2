# Design-System & Motion Spec Reference (DS v4 + Emil Kowalski + REA-Web + Tactile Design)

Distilled from Nomi's `better-design-system`, `better-motion`, `nomi-interface-craft`, `emilkowalski/skills` (MIT), `Atharvsinh-codez/REA-Web` (MIT), and `kosta4a/tactile-design` (MIT). Attach relevant specs verbatim in `create_handoff` when the approved design includes multi-step flows, bottom sheets, mobile web screens, micro-interactions, or scroll/load motion.

## 1. Animation Frequency Decision Framework (Should It Animate At All?)
| Interaction Frequency | Motion Decision |
|---|---|
| **100+×/day** (keyboard shortcuts, command palette toggle, fast list nav) | **Zero animation.** Instant response always beats decoration. |
| **10s/day** (hover fills, tab switches, row focus) | Minimal or none (`100-150ms` color/opacity only). |
| **Occasional** (modals, drawers, dropdowns, toasts) | Standard purposeful transition (`< 300ms`; drawers/toasts up to `400ms`). |
| **Rare / first-run** (onboarding, completion receipt, celebrations) | Measured delight (staggered entrance, gentle spring). |

- **Exact timings & easing:** Small micro-controls (`100-160ms`), tooltips/popovers (`125-200ms`), dropdowns/selects (`150-250ms`), sheets/dialogs/page swaps (`240-320ms`). Exits are `20-30%` shorter and travel less distance than enters.
- **Custom curves & bounded springs (never `ease-in` on entrances, never cartoon bounce):** Enter/interactive `--ease-out: cubic-bezier(0.23, 1, 0.32, 1)`; on-screen movement `--ease-in-out: cubic-bezier(0.77, 0, 0.175, 1)`; mobile drawer `--ease-drawer: cubic-bezier(0.32, 0.72, 0, 1)`. Prefer interruptible springs for drag/gesture-driven motion; on toggles and segmented controls, bound spring overshoot (`bounce: 0.12-0.2`) so the sliding pill never crosses its `4px` track inset.
- **In-place feedback, not gimmicks:** Each hovered list/table row fades its own fill in place (never slide one shared highlight bar across rows). Never show a toast for clipboard copy—swap the copy icon to a checkmark in place immediately (`1.5s`, then restore). Never put a checkmark/tick next to the chosen item inside a dropdown menu—signal selection with a subtle tonal fill instead.
- **Scale & perceived speed:** Button press `scale(0.97)` on `:active`; never animate from `scale(0)` (start at `scale(0.95-0.96)` + `opacity: 0` from trigger `transform-origin`; modals stay centered). Add `filter: blur(2px)` briefly during subtle icon/label swaps if the cut feels abrupt. Make subsequent toolbar tooltips open **instantly** (skip delay & animation) once one is already open.
- **First render stays still (unless reference specifies load entrance):** Default initial app state never animates in on mount. Disable transitions during light/dark theme switches so surfaces flip cleanly together. Only animate GPU-composited properties (`transform`, `opacity`, `clip-path`, `filter`)—never `transition: all`.
- **Review at 0.25x speed:** Remind Koda to verify complex multi-step transitions slowed down to spot clipped labels, blank overlap frames, or 1px layout shifts.

## 2. Micro-Interactions Protocol (Inventory & State Table)
Before wiring hover or press feedback in Koda, inventory every interactive element type in the code (`primary button`, `secondary button`, `text link`, `nav link`, `icon button`, `card link`, `input`, `select`, `checkbox`, `switch`, `tab`, `accordion trigger`, `menu item`, `copy button`) and hand off one state table row per type:

| Element | Rest | Hover | Press | Focus-visible | Disabled | Source |
|---|---|---|---|---|---|---|
| Primary button | `bg var(--accent)` | `bg` darken, `180ms ease` (arrow `+3px` only if present) | `scale(0.97)` `160ms var(--ease-out)` | `2px` ring, `2px` offset | `50%` opacity, no hover | default |
| Secondary button | `bg #fff`, `1px` ring | subtle border/tint shift, `150ms ease` | `scale(0.97)` `160ms var(--ease-out)` | `2px` ring, `2px` offset | `50%` opacity, no hover | default |
| Card link | base border/shadow | border/shadow shift, `200ms ease` (no lift unless specified) | `scale(0.99)` `140ms var(--ease-out)` | `2px` ring, `2px` offset | n/a | default |
| Icon button | transparent | neutral surface tint, `150ms ease` | `scale(0.95)` `120ms var(--ease-out)` | `2px` ring, `2px` offset | `40%` opacity, no hover | default |
| Input / Select | `1px var(--border)` | border darken, `150ms ease` | none | instant `2px` ring + border | muted fill, no hover | default |
| Switch | track off, thumb `x:0` | track tint shift, `150ms ease` | thumb subtle press | `2px` ring, `2px` offset | `50%` opacity | default |
| Copy button | copy icon | surface tint, `150ms ease` | `scale(0.95)` `120ms var(--ease-out)` | `2px` ring, `2px` offset | swap to check `1.5s`, then back | default |

Observed reference values outrank defaults. Rules for every row:
- **Retargetable CSS transitions only:** Never use `@keyframes` or JS libraries for hover/press so pointers leaving mid-transition reverse smoothly.
- **Named properties only:** `transition: background-color 180ms ease, transform 160ms var(--ease-out)`—never `transition: all`.
- **Zero hover layout shift:** Never animate `width`, `height`, `margin`, `padding`, `border-width`, or `top`/`left`. An element's box never changes size or nudges neighbors on hover.
- **Gate hover to fine pointers:** Wrap hover rules in `@media (hover: hover) and (pointer: fine)`; touch devices receive `:active` press feedback (`100-160ms`) instead.
- **Instant focus & zero keyboard motion:** `:focus-visible` rings appear instantly and are never suppressed. Never animate actions triggered from keyboard shortcuts. Disabled elements have zero hover or press response.
- **Defaults when unobserved:** Button hover `150-200ms ease` color/border shift; button press `scale(0.97) 160ms`; link arrow `translateX(3px) 200ms`; clickable card border/shadow shift `200ms` (lift only when designed); switch thumb `translateX 200ms var(--ease-out)`; copy icon check swap `1.5s`; tooltip `300ms` delay then instant across the same group.

## 3. Web Animations Protocol (Cheapest-Tool Ladder)
For marketing sites or references with explicit page-level motion (load entrances, scroll reveals, sticky headers, marquees, counters), write a motion spec and pick the **first** tool on this ladder that solves it:

| Animation | Elements | Trigger | From -> To | Duration | Delay/Stagger | Easing | Repeats | Source |
|---|---|---|---|---|---|---|---|---|
| Hero rise | `h1`, lead, CTA | load (only if ref animates) | `opacity 0, y 24px -> none` | `600ms` | `100ms`, `+80ms` | `cubic-bezier(0.23,1,0.32,1)` | once | observed / inferred |
| Logo ticker | logo row | always | `x 0 -> -50%` | `18s` | none | `linear` | infinite | observed |

1. **Entrance on load:** CSS `@keyframes` with `animation-fill-mode: both`.
2. **Scroll-triggered reveal:** CSS class toggled once by **one shared** `IntersectionObserver`.
3. **Scroll-linked progress:** CSS `animation-timeline: view()` inside `@supports` with a static fallback.
4. **Marquee, pulse, float:** CSS `@keyframes`, `infinite`.
5. **Counter, typewriter:** Small client component using `requestAnimationFrame`.
6. **Springs, layout, exit, shared-element moves:** `motion` package (only when genuinely needed).
7. **Pinned scroll scenes / complex timelines:** GSAP + ScrollTrigger (only when explicitly required, user-approved, and licence-cleared; never in Nomi `kind: video`).

Mandatory resilience & accessibility invariants:
- **Visible without JS:** Never hide elements in initial HTML/CSS for a reveal; apply pre-reveal hidden state only after JS confirms readiness (e.g., `html.js-ready`).
- **Fire once & zero leftover transforms:** Scroll reveals fire once and settle into the exact static resting layout (`transform: none` or `0`), so static screenshots match identically. Stagger items `30-80ms` without blocking clicks.
- **Accessible marquees & off-screen pause:** Duplicate track content, mark the clone `aria-hidden="true"`, pause on hover and focus-within, and freeze under `prefers-reduced-motion: reduce`. Pause expensive off-screen loops (canvas, video, large blurs).
- **Reduced motion & non-regression:** Every web animation provides a `prefers-reduced-motion: reduce` path—opacity fade only or static end-state, with all content immediately readable. Check interrupted transitions halfway and in reverse, and confirm post-motion static screenshots do not regress past the pre-motion layout match.

## 4. Standard Flow Patterns (Svelte 5 Cues)
- **Multi-step card (sign-in / verify / checkout):** Closed union step state; animate card height to measured inner wrapper (`bind:offsetHeight`), never `height: auto`; overlap outgoing/incoming steps in one `grid-area: 1 / 1` cell with `opacity + scale(0.96 -> 1)`; `Enter` advances, `Escape` steps back; focus OTP input synchronously on trigger tap with `inputmode="numeric"` and `tabular-nums`.
- **Full-screen mobile onboarding steps:** Push incoming step from `x: 100%` while outgoing moves to `-30%` and fades; keep the bottom action bar fixed outside `{#key step}` so it never slides; stagger title/body/CTA by `100ms` ONLY on welcome and completion screens; move focus to the new step heading after swap.
- **Mobile bottom sheets:** Sheet rises while backdrop fades; use a centered `36×5` grab handle with a `44px` hit area (tap also closes) instead of a corner `×`; vertical drag-to-dismiss activates after `3px` from handle/header (`touch-action: none`), follows 1:1 downward with `5%` upward resistance, commits past 50% height or fast flick; trap focus inside and restore on close.
- **Dialogs & mandatory gates:** On phone, stacked dialog footers put **confirm on top** (cancel below); in a "give something up" dialog (revoke, unlink, discard, downgrade), the **keep/safe option** takes primary weight. Mandatory gates (consent / terms / payment confirm): no drag-to-dismiss, no backdrop click close, no Escape close; calm entrance (`opacity + 8px rise + scale 0.98`).

## 5. Mobile-Native Web Polish (For Koda Handoff)
- **No sticky hover after tap:** Gate hover styles behind `@media (hover: hover) and (pointer: fine)` and set `-webkit-tap-highlight-color: transparent` with explicit `:active` feedback (`scale(0.97)`).
- **No iOS input auto-zoom:** Keep every `<input>`, `<textarea>`, and `<select>` at `>= 16px` font size on mobile viewports.
- **Real mobile viewport & safe areas:** Use `100dvh` (not `100vh`) and pad sticky headers/tab bars with `env(safe-area-inset-top)` / `env(safe-area-inset-bottom)`.
- **Clean touch & scroll containment:** `touch-action: pan-y` on horizontal carousels, `overscroll-behavior: contain` on scrollable drawers/modals, `user-select: none` on buttons/tabs, and `Intl.PluralRules` for dynamic counts (never `"1 members"`).
- **Theme browser surfaces:** Match `::selection`, `caret-color`, focus rings, scrollbars, and `text-underline-offset` to the product palette.

## 6. Agent-Friendly Component Library Rules
- Keep one flat component index listing every primitive and composite with its file path, closed variant props, and explicit "when NOT to use" boundary.
- Pair every visual token with a single semantic purpose so Koda never hardcodes arbitrary Tailwind colors (`bg-[#...]`) over system tokens.
