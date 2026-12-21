---
name: nomi-interface-craft
description: Nomi's interface craft rules, learned from all 21 issues of the Interfaces magazine (interfaces.dev) and REA-Web's micro-interactions, web-animations, and interactive-showcases disciplines, mapped onto v4 `$lib/ui` tokens and Svelte 5. Use before building or reviewing any v4 screen, form, transition, sheet, showcase, or gesture, above all multi-step flows (sign-in, verify, onboarding, consent), and whenever you are deciding whether something should animate at all.
---

# Interface craft for Nomi v4

Three layers, read in this order:

1. `DESIGN.md` (repo root) is Nomi's authoritative Design Agent constitution blending Nomi tokens, Interfaces.dev (21 issues), Emil Kowalski's web-craft skills, Taste Skill 2.6, and REA-Web.
2. `design-system` says where things live: layers, tokens, the component index and the "not X, use Y" list.
3. This skill holds the Svelte 5 judgment calls and Nomi v4 values; `better-*`, `emil-design-eng`, `mobile-native`, `apple-design`, `animate`, `interrupt-ui`, `fix-layout-shift`, `micro-interactions`, `web-animations`, `interactive-showcases`, `viewport-audit`, and `interface-review` carry the detailed workflows.

The magazine is paid. Never paste its text, code or demos into the repo. Write the rule in our own words and link the issue (sources at the end).

## 1. Judgment before polish

- **Ask whether it should exist, then whether it should move.** Removing an element or an animation is a valid fix. Adding is cheap now, so the default answer leans to less. (#12)
- **How often something is seen decides its motion.**
  - Seen many times a day (row hover, keystrokes, tab content, menus in the app): instant, or a color or opacity change within `--nv-dur-fast`.
  - A menu opened constantly animates only as it closes.
  - Expressive motion belongs to rare moments: the onboarding welcome, the finish screen, a first publish. A 300 ms animation on a menu opened 200 times a day costs a person about 6 hours a year. (#12, #19)
- **The invisible work is the job.** Accessibility, every breakpoint, load speed and edge cases matter as much as anything visible. (#17)
- **Ask for building blocks, not pictures.** "AuthCard on the code step, OtpInput, padding 16" gets the right result. "Make it look like this screenshot" changes everything. (#21)
- **Review every animation slowed down** to 0.25× and 0.125× (Chrome DevTools → Animations panel) before calling it done. Speed hides clipped labels, empty frames and one-pixel jumps. (#10)

## 2. Motion values, State-Table Discipline & Cheapest-Tool Ladder

| What moves | Duration | Easing | Starts from |
| --- | --- | --- | --- |
| Hover, color, focus ring | `--nv-dur-fast` | `ease` | — |
| Tooltip, icon swap, small exit | `--nv-dur-base` | `--nv-ease-out` | scale 0.97, or 4 px |
| Menu, popover, tab indicator, step swap inside a card | `--nv-dur-menu` | `--nv-ease-out` | scale 0.97, or 8 px |
| Dialog, bottom sheet, full-screen step on a phone | `--nv-dur-sheet` | `--nv-ease-out` | dialog scale 0.98; sheet 100% of its height |

- **Exits are quicker and smaller than entrances:** use the next token down, scale to 0.99, add 4 px of blur. A paired push and pop (both screens moving together) shares one duration.
- **Easing:**
  - `--nv-ease-out` for everything that enters, leaves or changes state;
  - `linear` only for loops (spinner, waiting beam);
  - never ease-in on an entrance, never bounce.
- **Press:** every enabled `Button` scales to 0.97 over about 200 ms (already in `Button.svelte`). A disabled button never moves.
- **Origin:** a popover or menu grows from the side of its trigger. A centred dialog grows from the centre. A corner badge grows from its corner. (#16, #19)
- **Interruptible:**
  - Anything a person can toggle uses a CSS transition, Svelte's two-way `transition:` or a `Spring` or `Tween`, all of which reverse mid-flight.
  - `in:`/`out:` pairs, `@keyframes` and View Transitions run a fixed timeline, so keep them for one-shot sequences. (#8, #19)
- **First render:** the default state never animates in. Svelte transitions are local by default, so don't add `|global`.
- **Reduced motion means less motion, not none:**
  - keep opacity and color;
  - drop translate, scale and blur;
  - stop loops and show a static mark instead.
  - In CSS, put movement inside `@media (prefers-reduced-motion: no-preference)`, so forgetting it fails safe. In JS, read `prefersReducedMotion` from `svelte/motion`. (#15, #19)
- **What to animate:**
  - only `transform`, `opacity`, `filter` (blur `<= 4px`) and `clip-path`, plus height only when measured for accordions/multi-step cards;
  - progress bars animate `transform: scaleX(...)` from `transform-origin: left center`, never `width`;
  - never `left`/`top`, never `transition: all`, never `scale(0)` entrances (start from `0.95–0.98`);
  - never drive a child's `transform` via a parent CSS variable during drags;
  - turn transitions off during a theme switch.
- **Mobile-native & touch craft (Emil + `apple-design`):**
  - gate all hover rules behind `@media (hover: hover) and (pointer: fine)`;
  - set `touch-action: manipulation`, `-webkit-tap-highlight-color: transparent`, and `user-select: none` on controls (never on message/body text);
  - inside `@container (max-width: 440px)`, upgrade card footer buttons to `min-height: 44px; font-size: var(--nv-text-control); border-radius: var(--nv-r-md)` with 100% single CTAs, 50/50 secondary+primary pairs, or 3+ buttons as 2 secondary 50/50 on row 1 above a full-width primary on row 2 preserving DOM order = visual order (see `.claude/rules/mobile-adaptive-components.md`).

### Micro-interactions state-table discipline (`micro-interactions`)

Inventory every interactive element type in the build once (primary/secondary button, text/nav/card link, icon button, input, select, checkbox, switch, tab, accordion trigger, menu item, copy button) and specify all five states explicitly, labeling `Source` in strict evidence order (`observed` → `inferred` → `default`):

| Element | Rest | Hover | Press | Focus-visible | Disabled | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Primary button (`variant="primary"`) | `--nv-accent` fill | `@media (hover: hover)` subtle shift, `--nv-dur-fast` `ease` | `scale(0.97)` on pointer-down, zero delay (`< 100ms`) | Instant `2px solid var(--nv-accent)` ring | Reduced contrast/opacity, zero hover or press | default |

- **Box-stability rule:** An element's box never changes size between states (no hover padding/border jump that shifts neighbors; copy buttons swap icon rather than label).
- **Keyboard silence:** Never animate items triggered solely by keyboard typing or shortcut sequences.
- **Verification:** Confirm press feedback `< 100ms` via Event Timing API, capture real `Tab` focus rings (especially `:has(:focus-visible)` containers), and confirm the resting page matches static layout parity.

### Cheapest-tool ladder & resting-layout invariant (`web-animations`)

Always choose the first option in this ladder that solves the motion — never add a library just because an external reference used one:

| Need | Cheapest tool |
| --- | --- |
| Hover, press, focus, toggle, micro-feedback | CSS transitions naming exact properties |
| Entrance on load; marquee, pulse, float | CSS `@keyframes` (`animation-fill-mode: both`, or `infinite` paused off-screen & on hover/focus) |
| Public-page reveal when scrolled into view | One shared `IntersectionObserver` toggling a CSS class once (app shell routes skip scroll reveals) |
| Progress tied to scroll position | CSS scroll-driven animation (`animation-timeline: view()`) inside `@supports` with a static fallback |
| Counter, typewriter | Small client block using `requestAnimationFrame` |
| Springs, layout animation, exit, shared-element moves | Svelte `Spring` / `Tween` / `crossfade()` / `animate:flip` (or `motion` only outside Svelte) |
| Pinned scroll scenes or complex timeline choreography | GSAP + ScrollTrigger only when clearly required and dependency approved |

- **Visible without JS:** Content is complete and readable with JavaScript disabled. Hide elements before a reveal only after script readiness is confirmed (e.g. `html.js-ready`), never leaving blank sections if JS fails or stalls.
- **Resting state = static layout:** Every animation ends at its exact resting static layout with zero leftover transforms; reveals fire once unless specified otherwise.

## 3. Svelte 5 equivalents

The magazine's examples use Motion for React. We don't add Motion. Translate instead:

| Magazine | Nomi |
| --- | --- |
| AnimatePresence + `key` | `{#key step}` with `in:`/`out:` |
| `popLayout` (old and new in one place) | Stack both in one grid cell (`grid-area: 1 / 1`) |
| `MotionConfig` | The `--nv-dur-*` / `--nv-ease-out` tokens and one shared params object |
| `layoutId` | One persistent element moved with `transform`, `crossfade()` send/receive, or `animate:flip` in keyed lists |
| `useMeasure` | `bind:offsetHeight` on an inner wrapper |
| `drag`, motion values | Pointer events + `setPointerCapture` + `Spring` (`set(v, { instant: true })` while dragging, spring to the snap point on release) |
| `whileTap`, `whileHover` | `:active`, and `:hover` inside `@media (hover: hover)` |
| `whileInView` | We don't do scroll reveals inside the app |

## 4. Flow patterns & Interactive Showcases

### Multi-step card: sign-in, then verify (#11)

- **Steps:** a closed union, for example `'method' | 'email' | 'code'`.
- **Height:**
  - The card animates to the measured height of an inner wrapper, never to `auto`.
  - The measurement is 0 on mount, so give the first step a known height or skip the transition until the first measure.
- **Content swap:** the old and new step overlap. Opacity plus scale 0.96 → 1 over `--nv-dur-menu`.
- **Keys:**
  - Enter moves forward.
  - Escape on desktop goes back a step before it leaves.
  - On a phone, the top-left chevron and the system back gesture pop a step: use shallow routing (`pushState`).
- **Code step:**
  - Focus the OTP input synchronously inside the tap that sent the email; iOS raises the keyboard only then.
  - `autocomplete="one-time-code"`, `inputmode="numeric"`, `tabular-nums` on the slots.
- **Continue** is disabled only while the field is empty. Everything else is checked on submit.
- **Waiting visuals** (a rotating beam, 1.25 s linear) run only while a real request is in flight; under reduced motion they become a static ring. No fake progress.
- **Selection and tabs:**
  - Labels and buttons on app-like screens get `user-select: none`; content stays selectable.
  - Method tabs move one indicator element with `transform`.

### Full-screen steps on a phone (onboarding)

- **Push:**
  - the new step comes in from x 100%;
  - the old one moves to −30% and fades;
  - back reverses both, with one shared `--nv-dur-sheet`.
  - Set the direction before changing the step.
- **The bottom action bar sits outside `{#key}`,** so it never slides. Its label cross-fades with a 4 px rise.
- **Desktop:** no full-width slides. Step content moves ±8 px with a fade and the card height animates.
- **Staggered entrances,** 100 ms between title, text and actions, only on the welcome and finish screens. Repeated steps swap plainly.
- **After a swap,** focus moves to the new step's heading. The progress marks the current step with `aria-current="step"`, and the "2 dari 5" counter uses `tabular-nums`.

### Bottom sheets (`Dialog` and `Popover` on a phone)

- **Open and close:** the sheet rises over `--nv-dur-sheet` while the backdrop fades over `--nv-dur-menu`. The exit is shorter. (Modal `Dialog`/`Popover` bottom sheets only — Muse-style left slide-push navigation drawers translate main content at `scale(1)` with zero dark scrim and zero edge drop shadow.)
- **Drag to dismiss:**
  - y axis only; it takes over after about 3 px;
  - it starts from the handle or header, or from content already scrolled to the top;
  - it follows the finger 1:1 downward and resists upward (about 5%);
  - it dismisses past half its height or on a fast flick, otherwise it springs back.
  - `touch-action: none` on the handle.
- **Focus:** moves in on open, stays trapped inside, returns to the trigger on close. Escape closes, except on gates.

### Gates: consent and changed terms

- No dismiss gesture, no backdrop close, and Escape does nothing. A dismiss gesture would suggest the gate is optional.
- A full screen on a phone.
- A calm entrance: opacity, an 8 px rise and scale 0.98 over `--nv-dur-sheet`.

### Swipe rows, if we ever need them (#6, #7)

- Axis lock, momentum off, about 5% elastic past the ends.
- Snap points, with the commit threshold at half the distance.
- Actions revealed one by one as the distance grows.
- Always a non-drag way to the same actions.

### Interactive showcases (`interactive-showcases`)

A static picture of an operable widget is never a showcase. Every interactive section (tabs, FAQ accordions, carousels, pricing toggles, comparison sliders, copyable code, scripted demos) must be built as **real accessible DOM**:

| Showcase | Element and roles | Keyboard contract |
| --- | --- | --- |
| Feature or code switcher | `role="tablist"`, `role="tab"`, `role="tabpanel"` | Arrow keys move, Home/End jump, Tab leaves |
| FAQ / expandable rows | `<button aria-expanded aria-controls>` or `<details>` | Enter and Space toggle |
| Galleries / testimonials / logos | Scroll-snap list + accessible Previous/Next buttons | Focusable controls, arrow keys when focused |
| Mode / billing toggle | `role="switch"` or radio group | Space toggles, arrows in radio group |
| Before / after comparison | `<input type="range">` over two stacked images | Arrow keys move handle |
| Code sample | `<button>` with `aria-live="polite"` status + constant-width icon swap | Enter and Space |
| Lightbox / video modal | `<dialog>` with `showModal()` | Escape closes, focus trapped and returned |
| Video section | `<video>` with WebP poster, controls, `preload="none"` + HLS/206 stream | Native |
| Scripted product demo | Real DOM timeline with explicit Pause control | Pauses on hover & focus, stops off-screen, static under reduced motion |

- **Tallest-state height reservation (0.00 CLS):** Reserve the height of the tallest state (CSS Grid single-cell `grid-area: 1 / 1` overlay or measured container `min-height`) so switching tabs, accordions, or demo steps never jumps the page.
- **Server-complete state 1:** Render the default state on the server so the showcase is complete before JS loads and in static screenshots.
- **Honest states:** Collect real state copy; mark unavailable reference states `inferred` (never invent testimonials, prices, customer names, or metrics). Keep transitions under 300 ms.

## 5. Forms and input (#14, #15, #18)

- **A real `<form>`:** Enter submits and password managers recognise it. Native elements first.
- **Labels and placeholders:** a visible label above every field; the placeholder only shows an example ("cth. …"). Indonesian copy follows `bahasa-indonesia-plain`.
- **Validate on submit:**
  - give every invalid field `aria-invalid`;
  - tie its message with `aria-describedby`;
  - focus the first invalid field.
  - A form-level `role="alert"` only for a failure that blocks everything.
- **The right keyboard and autofill:** `type="email"` + `autocomplete="email"`, `autocomplete="name"`, `organization`, `url`, `one-time-code`, and `enterkeyhint="next"` or `"go"`.
- **Never block paste.** Inputs are 16 px or larger on a phone (`@media (pointer: coarse)` / mobile rules), so Safari never zooms. Never set `maximum-scale`.
- **An error is never color alone:** an icon and a sentence go with it.
- **Never expose raw error codes in UI (critical):** never render HTTP status numbers, internal backend keys (`429 · too_many_codes`, `410 · expired`, `502 · email_failed`), OAuth provider error slugs, or stack traces inside alerts or error states. State what happened in plain language and what to do next; log technical codes server-side only.

## 6. Type (#13, #14)

- **Sizes:** use the 5-step `--nv-text-*` tokens in `src/lib/ui/tokens.css` (`--nv-text-kpi`, `--nv-text-title`, `--nv-text-body`, `--nv-text-control`, `--nv-text-meta`), never ad-hoc half-pixel sizes. (Legacy `app.css` classes such as `text-ui`/`text-phone*` apply only to legacy v3 `$lib/ds` routes.) Nothing below 12 px for text people must read.
- **Spacing:**
  - headings near 1.1 line height, with slightly negative tracking at display sizes;
  - body 1.5–1.6;
  - prose capped near 65 characters.
- **Wrapping:**
  - `text-wrap: balance` on headings;
  - `pretty` on short descriptions;
  - neither on long prose.
- **Numbers:** `tabular-nums` on any number that changes or lines up: code slots, step counters, timers, prices, KPI tiles, tables.
- **Truncation and long strings:**
  - every truncated value has a way to see it in full;
  - long URLs and ids get `overflow-wrap: anywhere`;
  - a flex child that holds text gets `min-width: 0`.
  - Protect narrow `320px` viewports at `20px`/`32px` large-font scaling so prices/currency units don't split awkwardly or clip.
- **Characters:** typographic quotes and the single ellipsis character (“ ” ’ …) in copy.
- **Case:** uppercase comes from CSS; the copy stays sentence case.
- **Fonts:** `font-synthesis: none`, so the browser never fakes a weight or an italic.

## 7. Color (#2, #3)

- **Tokens only** (`--nv-*`, OKLCH).
- **Building sets:**
  - a set of hues (chart series, goal cards) keeps lightness and chroma and moves only hue;
  - a set of shades moves only lightness;
  - stay inside the gamut, because a clipped color drifts.
- **Gradients:**
  - interpolate `in oklab`; say so explicitly on radial layers too;
  - `in oklch` only when the hue arc is the point.
- **Contrast:** check against what is really behind the text. On the aura mist or a photo, small text sits on a solid surface (`--nv-surface`, pure white `oklch(1 0 0)` in Light mode).
- **Charts:**
  - one OKLCH row built from our hues;
  - marks at 3:1 or more against the surface;
  - labels or a table alternative, never color as the only signal.

## 8. Surfaces and details (#8, #18, #19)

- **Concentric radius:** outer = inner + gap. An `--nv-r-sm` (8 px) control inside 6 px of padding sits in an `--nv-r-lg` (14 px) container.
- **Depth:** layered shadow tokens (`--nv-panel-shadow`, `--nv-shadow-card`, `--nv-shadow-float`) instead of a hard border on surfaces over imagery or the aura. On Light mode marketing frames, Aura canvases, and OG cards, pair pure white `--nv-surface` (`oklch(1 0 0)`) with hairline `1px solid var(--nv-border)`.
- **Images and avatars:**
  - images get `outline: 1px solid var(--nv-img-outline); outline-offset: -1px`;
  - avatars follow the border language of whatever sits next to them.
- **Optical alignment:** on an icon-and-label button, trim the icon side's padding by about 4 px. Nudge triangle glyphs toward their visual centre.
- **Copied states:**
  - "Copied" swaps the icon, not the label, so the width never shifts;
  - the icon cross-fades with scale 0.25 → 1, opacity and blur 4 px → 0.
- **Tooltips:** once one is showing, its neighbours open instantly for a short window.
- **Phone panes:** full-height panes use `100dvh`, and the main action lives in stable chrome.

## 9. Accessibility floor (#15, #19)

- **Focus:**
  - the `:focus-visible` ring from `tokens.css`; never `outline: none` without a replacement;
  - `tabindex` only `0` or `-1`; verify `:has(:focus-visible)` wrappers with real `Tab` captures.
- **Hit areas:**
  - 44 px on touch;
  - 32 px or more for desktop icon controls, extended with a pseudo-element;
  - no dead gaps between list rows.
- **Names:**
  - an icon-only button's name says the action ("Salin tautan"), with the icon `aria-hidden`;
  - visible text and the accessible name match, for voice control.
- **Live regions:**
  - `polite` for status, mounted before updates arrive (`Toast`);
  - `assertive` only for things that hurt when late, such as a session expiring.
- **Hover:** hover styles sit inside `@media (hover: hover)`.
- **Shortcuts:** use sequences or modifiers, never a single key for anything destructive, and ignore them while a field has focus.
- **Decoration:** `alt=""`, `aria-hidden` and `pointer-events: none`.

## 10. Keeping agents on the system (#21)

Our setup already follows the article:
- code is the source of truth;
- one-way layers;
- closed unions;
- a lint-synced `INDEX.md`;
- the `design-system` skill.

On top of that:

- **`class` on a `$lib/ui` component only places it** (margin, grid or flex placement, a width within a layout). It never restyles it (radius, height, padding, color). Need a new look? Add a variant.
- **A lint message names the fix,** not only the fault.
- **After a visual change, take screenshots and look at them:** 1280, 820, 390, and 320 (plus `20px`/`32px` reflow). Report what you saw running and what you didn't as two lists ending with a `Coverage:` line; anything unseen is "unverified".
- **Turn repeat corrections into rules:** when the same correction comes up twice, add it to the `design-system` skill.

## Before you hand off

- [ ] Every interactive element has a complete `Rest / Hover / Press / Focus-visible / Disabled` state table with zero box-size shifts, Event Timing `< 100ms`, and real `Tab` verification.
- [ ] Every animation passes the frequency test, uses the cheapest tool on the ladder, stays visible without JS, ends at the resting static layout, has a reduced-motion form, and was watched at 0.125×.
- [ ] Durations and easing come from the `--nv-dur-*` / `--nv-ease-out` tokens. Nothing bounces, nothing uses `transition: all`.
- [ ] Interactive showcases use real accessible DOM, render state 1 on the server, reserve the tallest state's height for 0.00 CLS, and pause autoplay on hover/focus/off-screen.
- [ ] Popovers grow from their trigger. Anything toggled can reverse mid-flight.
- [ ] Forms validate on submit, focus the first invalid field and use the right `autocomplete`, `inputmode` and `enterkeyhint`.
- [ ] Focus moves on step changes and is trapped in sheets. Back pops a step on a phone. Gates can't be dismissed.
- [ ] Touch targets are 44 px. Inputs are 16 px or larger on a phone. Every number that changes or lines up is `tabular-nums`.
- [ ] No color-only signal. Text contrast is checked against the real background, in dark and light.
- [ ] Screenshots at 1280, 820, 390, and 320 (`20px`/`32px` reflow), ending with a `Coverage:` line separating observed checks from what is unverified.

## Sources

All issues are by Jakub Krehel, except #16 (Jakub Antalik). The links need an Interfaces subscription.

| # | Issue | Used in |
| --- | --- | --- |
| 1 | [Introduction](https://interfaces.dev/magazine/issues/introduction) | 1 |
| 2 | [What are OKLCH colors?](https://interfaces.dev/magazine/issues/what-are-oklch-colors) | 7 |
| 3 | [Understanding gradients](https://interfaces.dev/magazine/issues/understanding-gradients) | 7 |
| 4 | [How I use shared layout animations](https://interfaces.dev/magazine/issues/how-i-use-shared-layout-animations) | 3 |
| 5 | [Using AI as a design engineer](https://interfaces.dev/magazine/issues/using-ai-as-a-design-engineer) | 10 |
| 6 | [Drag gestures on the web](https://interfaces.dev/magazine/issues/drag-gestures-on-the-web) | 4 |
| 7 | [Using gestures in Motion](https://interfaces.dev/magazine/issues/using-gestures-in-motion) | 3, 4 |
| 8 | [Details that make interfaces feel better](https://interfaces.dev/magazine/issues/details-that-make-interfaces-feel-better) | 2, 8 |
| 9 | [Sharing your work online](https://interfaces.dev/magazine/issues/sharing-your-work-online) | — |
| 10 | [Reviewing your animations](https://interfaces.dev/magazine/issues/review-your-animations) | 1 |
| 11 | [Building an animated sign-in dialog](https://interfaces.dev/magazine/issues/building-an-animated-sign-in-dialog) | 4 |
| 12 | [Less is more, more or less](https://interfaces.dev/magazine/issues/less-is-more) | 1 |
| 13 | [Typography manual for the web](https://interfaces.dev/magazine/issues/typography-manual-for-the-web) | 6 |
| 14 | [Working with type](https://interfaces.dev/magazine/issues/working-with-type) | 5, 6 |
| 15 | [Accessibility as craft](https://interfaces.dev/magazine/issues/accessibility-as-craft) | 2, 5, 9 |
| 16 | [4 principles of transition](https://interfaces.dev/magazine/issues/4-principles-of-transition) | 2 |
| 17 | [The invisible side of design engineering](https://interfaces.dev/magazine/issues/the-invisible-side-of-design-engineering) | 1 |
| 18 | [Interface cheat sheet](https://interfaces.dev/magazine/issues/cheat-sheet) | 5, 8 |
| 19 | [Can you tell the difference?](https://interfaces.dev/magazine/issues/can-you-tell-the-difference) | 1, 2, 8, 9 |
| 20 | [The era of personal software](https://interfaces.dev/magazine/issues/the-era-of-personal-software) | — |
| 21 | [Building an agent-first design system](https://interfaces.dev/magazine/issues/building-an-agent-first-design-system) | 1, 10 |
