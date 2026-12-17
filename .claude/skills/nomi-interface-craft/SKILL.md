---
name: nomi-interface-craft
description: Nomi's interface craft rules, learned from all 21 issues of the Interfaces magazine (interfaces.dev) and mapped onto v4 `$lib/ui` tokens and Svelte 5. Use before building or reviewing any v4 screen, form, transition, sheet or gesture, above all multi-step flows (sign-in, verify, onboarding, consent), and whenever you are deciding whether something should animate at all.
---

# Interface craft for Nomi v4

Three layers, read in this order:

1. `DESIGN.md` (repo root) is Nomi's authoritative Design Agent constitution blending Nomi tokens, Interfaces.dev (21 issues), and Emil Kowalski's 16 web-craft skills.
2. `design-system` says where things live: layers, tokens, the component index and the "not X, use Y" list.
3. This skill holds the Svelte 5 judgment calls and Nomi v4 values; the `better-*`, `emil-design-eng`, `mobile-native`, `apple-design`, `animate`, `interrupt-ui`, `fix-layout-shift`, `viewport-audit`, and `interface-review` skills carry the detailed workflows.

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

## 2. Motion values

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
- **Mobile-native & touch craft (Emil + Apple HIG):**
  - gate all hover rules behind `@media (hover: hover) and (pointer: fine)`;
  - set `touch-action: manipulation`, `-webkit-tap-highlight-color: transparent`, and `user-select: none` on controls (never on message/body text);
  - inside `@container (max-width: 440px)`, upgrade card footer buttons to `min-height: 44px; font-size: 13.5px; border-radius: var(--nv-r-md)` with full-width single/stacked CTAs or equal 50/50 secondary+primary pairs (see `.agents/rules/mobile-adaptive-components.md`).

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

## 4. Flow patterns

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

- **Open and close:** the sheet rises over `--nv-dur-sheet` while the backdrop fades over `--nv-dur-menu`. The exit is shorter.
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

## 5. Forms and input (#14, #15, #18)

- **A real `<form>`:** Enter submits and password managers recognise it. Native elements first.
- **Labels and placeholders:** a visible label above every field; the placeholder only shows an example ("cth. …"). Indonesian copy follows `bahasa-indonesia-plain`.
- **Validate on submit:**
  - give every invalid field `aria-invalid`;
  - tie its message with `aria-describedby`;
  - focus the first invalid field.
  - A form-level `role="alert"` only for a failure that blocks everything.
- **The right keyboard and autofill:** `type="email"` + `autocomplete="email"`, `autocomplete="name"`, `organization`, `url`, `one-time-code`, and `enterkeyhint="next"` or `"go"`.
- **Never block paste.** Inputs are 16 px or larger on a phone (the `phone` text step), so Safari never zooms. Never set `maximum-scale`.
- **An error is never color alone:** an icon and a sentence go with it.
- **Never expose raw error codes in UI (critical):** never render HTTP status numbers, internal backend keys (`429 · too_many_codes`, `410 · expired`, `502 · email_failed`), OAuth provider error slugs, or stack traces inside alerts or error states. State what happened in plain language and what to do next; log technical codes server-side only.

## 6. Type (#13, #14)

- **Sizes:** use the steps in `app.css` (`text-body`, `text-ui`, `text-caption`, `text-phone*`, `text-heading`), never an ad-hoc size. Nothing below 12 px for text people must read.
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
- **Contrast:** check against what is really behind the text. On the aura mist or a photo, small text sits on a solid surface.
- **Charts:**
  - one OKLCH row built from our hues;
  - marks at 3:1 or more against the surface;
  - labels or a table alternative, never color as the only signal.

## 8. Surfaces and details (#8, #18, #19)

- **Concentric radius:** outer = inner + gap. An `--nv-r-sm` (8 px) control inside 6 px of padding sits in an `--nv-r-lg` (14 px) container.
- **Depth:** layered shadow tokens (`--nv-panel-shadow`, `--nv-shadow-card`, `--nv-shadow-float`) instead of a hard border on surfaces over imagery or the aura.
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
  - `tabindex` only `0` or `-1`.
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
- **After a visual change, take screenshots and look at them:** 390 and 1280 wide, plus 820 and 320 for flows. Report what you saw running and what you didn't as two lists; anything unseen is "unverified".
- **Turn repeat corrections into rules:** when the same correction comes up twice, add it to the `design-system` skill.

## Before you hand off

- [ ] Every animation passes the frequency test, has a reduced-motion form and was watched at 0.125×.
- [ ] Durations and easing come from the `--nv-dur-*` / `--nv-ease-out` tokens. Nothing bounces, nothing uses `transition: all`.
- [ ] Popovers grow from their trigger. Anything toggled can reverse mid-flight.
- [ ] Forms validate on submit, focus the first invalid field and use the right `autocomplete`, `inputmode` and `enterkeyhint`.
- [ ] Focus moves on step changes and is trapped in sheets. Back pops a step on a phone. Gates can't be dismissed.
- [ ] Touch targets are 44 px. Inputs are 16 px or larger on a phone. Every number that changes or lines up is `tabular-nums`.
- [ ] No color-only signal. Text contrast is checked against the real background, in dark and light.
- [ ] Screenshots at 1280, 820, 390 and 320. The report separates what was seen from what is unverified.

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
