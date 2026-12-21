# Design: make it look made by a person with taste

Every project ships with a deliberate, modern look, even a two-screen todo app. The bar: someone who opens it should not be able to tell it was generated. Decide the look before writing components, write it down as tokens in CSS, then build every screen from those tokens.

## Authority order (When your brief has an approved design from Sora)

The person already chose the look with Sora, so that design wins over every rule in this guide, including the "never do these" list below. If it has a gradient, a glow, glass, a big centred hero, custom motion, or anything else the list bans, build it as designed: its colours, fonts, radii, layout, tokens, and components as the handoff and preview show. The list applies only when there is no approved design, and so does picking a direction. Use the rest of this guide only for what the design leaves out: states it doesn't show, focus rings, how it works at 375px, micro-interactions, accessible showcase mechanics, and real copy.

Resolve any conflict in this strict order:
1. **Explicit user requirements and Sora's approved design/handoff** (always wins).
2. **Authorized supplied content and assets** (user copy, logos, product images).
3. **Observable reference evidence** (when working from a reference URL or screenshot, label decisions **Observed**, **Inferred**, or **Substituted**—never copy third-party scripts, trackers, or commercial font files).
4. **Existing product design system and repository conventions.**
5. **Standalone defaults in this guide** (applied only when there is no approved design from Sora, or for unspecified states).

## What reads as "AI slop" (never do these)

- Purple/indigo-to-pink or blue-to-purple gradients: on the hero, on buttons, on text (`bg-clip-text text-transparent` headlines). No gradient text at all.
- Glowing blurred blobs, floating orbs, aurora backgrounds, grain-on-gradient heroes.
- Glassmorphism everywhere (`backdrop-blur` cards on a gradient).
- Emoji as icons or decoration (🚀 ✨ 💡 🔥), sparkle icons, "AI-powered" badges. Always use SVG icons (`@lucide/svelte`, `lucide-react`, or 24px `currentColor` inline SVG).
- The template landing page: centered "Welcome to X" + subtitle + two buttons, then a row of three identical icon cards, then fake testimonials, then a four-column footer. A tool is not a landing page: its first screen is the tool.
- Everything in a `rounded-2xl shadow-lg` card, and cards inside cards. Identical card grids.
- Coloured accent stripes on a card's edge (`border-left: 4px solid` an accent, inset shadows), uppercase eyebrow labels, `01/02` step numbers, routine arrows, and a big initial letter in a coloured square decorating each card. A card is its title, a line or two of content and one quiet meta line.
- Default Tailwind look: Inter/system font, `slate` greys, `indigo-600` buttons, `gray-50` page.
- Marketing filler copy: "Unlock", "Seamless", "Elevate", "Revolutionize", "Effortlessly", "Your all-in-one…", "Supercharge". Fake numbers ("10k+ happy users"), lorem ipsum, "John Doe".
- Hover effects on everything (scale-105, glow, bounce); spinning or pulsing decoration.
- Fake status chrome: "Live", "Online", "Beta", "New", "AI" pills with a pulsing or glowing dot (`animate-pulse`, `animate-ping`, `shadow-[0_0_…]`), dimmed neon or translucent "glow" colours, and status dots that don't reflect anything real. A status appears only when the app has a real state to show (an order's progress, a sync that failed), as plain text in a solid token colour, with a static dot at most. Nothing glows; nothing blinks.
- Dark mode as pure black with neon accents.

## What to do instead (Taste 2.6 + Copywriting)

### 1. Pick one direction that fits the subject
Choose from these (or a clear variation) and stick to it on every screen:

- **Editorial**: serif display face, generous margins, hairline rules, an off-white paper background, one ink colour plus one accent. Good for journals, reading lists, recipes, notes.
- **Swiss utility**: a sharp grotesk, strict grid, left-aligned everything, dense but calm tables, one saturated accent used only for the primary action and selection. Good for trackers, dashboards, finance, admin tools.
- **Soft tactile**: warm tinted neutrals, large radii used consistently, subtle inner borders instead of shadows, friendly rounded sans. Good for habit apps, personal tools, kids, wellness.
- **Bold graphic**: big confident type, flat blocks of colour, thick borders, no shadows, playful but disciplined. Good for games, events, portfolios, small shops.

### 2. Tokens first (Tailwind v4 `@theme`)
Define colour, type and radius once in the main CSS file and use only these utilities after.
In a SvelteKit or React project built with shadcn-svelte or shadcn/ui, its variables (`--background`, `--foreground`, `--primary`, `--muted`, `--border`, `--radius`…) are these tokens: put the values below into them, as the components guide shows. Elsewhere:

```css
@import 'tailwindcss';

@theme {
  --font-display: 'Fraunces', ui-serif, Georgia, serif;
  --font-sans: 'Inter Tight', ui-sans-serif, system-ui, sans-serif;

  /* Neutrals tinted toward the accent's hue, not plain grey. */
  --color-paper: oklch(98.5% 0.008 85);
  --color-surface: oklch(96% 0.01 85);
  --color-line: oklch(89% 0.012 85);
  --color-muted: oklch(52% 0.02 85);
  --color-ink: oklch(22% 0.02 85);
  /* One accent. Use it for the primary action, links and the selected state. Nothing else. */
  --color-accent: oklch(55% 0.15 35);
  --color-accent-ink: oklch(98% 0.01 35);

  --radius-card: 0.75rem;
}

@media (prefers-color-scheme: dark) {
  :root {
    --color-paper: oklch(18% 0.012 85);
    --color-surface: oklch(22% 0.014 85);
    --color-line: oklch(32% 0.014 85);
    --color-muted: oklch(70% 0.02 85);
    --color-ink: oklch(94% 0.01 85);
    --color-accent: oklch(70% 0.14 35);
    --color-accent-ink: oklch(18% 0.02 35);
  }
}

body { @apply bg-paper text-ink font-sans antialiased; }
```

Change the hue (85 and 35 above), the fonts and the radius to fit the direction; never ship these exact values for every project. Load fonts with one `<link>` to Google Fonts in the HTML head (`display=swap`, only the weights you use). Good pairings: Fraunces + Inter Tight, Instrument Serif + Instrument Sans, Bricolage Grotesque + Geist, Space Grotesk + IBM Plex Sans, Familjen Grotesk + Inter, DM Serif Display + DM Sans. One display face, one text face, at most (plus one monospace face when showing code, logs, or tabular specs).

### 3. Openings, Page Rhythm & Dashboard Evidence (Taste 2.6)
- **3-second public openings:** On landing pages and sites, make the subject, concrete offer, and next action unmistakable in three seconds. Let one subject or typographic idea dominate. Add one fact the picture cannot tell you in at most one short paragraph; cut slogans and setup questions. Move prices with terms, captions, choices, and secondary controls below unless asked.
- **Full-site rhythm (~8 distinct sections unless scoped smaller):** Explain the offer on the first scroll; answer one new question with concrete evidence per section; **vary scale midway** (never stack identical card rows). Exclude nav, breaks, notes, dialogs, and footer from the section count.
- **Tools & dashboards (no section quota):** Start directly inside the task. **Pair answers with evidence and edits with visible effects.** Group labels, values, and units together at reading size, explain blocked or empty states clearly, and reconcile totals immediately after filtering.
- **Interaction continuity:** Start interactive views with a working example, keep controls beside their results, preview visual choices directly on labeled buttons, restore choices, focus, and scroll position on return, and preserve native scroll, keyboard, and touch behavior.

### 4. Taste Copywriting (Plain & Precise)
- Use ordinary, direct language and sentence case (no exclamation marks).
- Use 2–4 word action + object button labels ("Save invoice", "Send update"—never ambiguous labels; "Send" must actually send). Keep limits beside actions ("Up to 5 MB CSV").
- Say what changed and give the smallest next fix on errors; name the affected items on retry buttons ("Retry 2 failed uploads"). Say clearly when a cause or result is unknown; never fabricate proof, testimonials, outcomes, timings, or urgency.
- Check denominators, counts, and totals when formatting metrics; round once from raw counts.

### 5. Type, Layout & Colour
- **Type:** Page titles 2.25–3.5rem (`tracking-tight`, `leading-[1.05]`), section heads ~1.25rem, body 1rem, meta 0.8125rem in `text-muted`. Use `tabular-nums` on tables, prices, timers, and counters. Keep reading prose `<= 65ch` wide.
- **Layout:** Mobile first (`16px` side gutters, `>= 44px` touch targets, `>= 16px` inputs to prevent iOS zoom, `100dvh` + safe-area insets). Left-align text; centre only short standalone states. Use whitespace and `1px border-line` dividers before reaching for cards—lists are rows, not cards. One consistent radius scale everywhere.
- **Colour:** Neutrals carry the page; the accent appears in a few deliberate places. Status tokens (`success`/`warning`/`danger`) sit quietly with the palette and meet WCAG AA contrast in light and dark modes.

## Bring-It-to-Life Rules (REA-Web 3-Layer Order)

Settle the **static resting layout first** (matching Sora's design or your layout grid), then add interactivity in this order so motion never hides geometry defects:

### 1. Interactive Showcases (Real Accessible DOM + Zero CLS)
Never leave tabs, accordions, carousels, or pricing switches as static mockups:
- **Real elements & roles:** Tabs (`role="tablist"`, `role="tab"`, `role="tabpanel"`, `ArrowLeft`/`ArrowRight`, `Home`/`End`, `Tab` exits); Accordions (`<button aria-expanded aria-controls>` or native `<details name="...">`); Carousels (`scroll-snap-type: x mandatory`, `touch-action: pan-y`, focusable Prev/Next `<button>`s); Pricing toggle (`role="switch"` or radio group); Before/after comparison (`<input type="range">` over stacked images); Lightbox/modals (`<dialog>.showModal()`).
- **Typed state arrays & zero CLS:** Store panel/slide content in typed arrays next to the component. Render the first state on the server so SSR/static views are complete without JS. Reserve the tallest panel's height (e.g., CSS Grid single cell `grid-area: 1 / 1` with `visibility: hidden` on inactive panels) so switching states causes `0px` vertical jump.
- **Autoplay & forms:** Any auto-advancing demo or slider must have a visible Pause button, pause on hover and focus-within, stop off-screen, and freeze cleanly under `prefers-reduced-motion: reduce`. Keep sign-in, checkout, and payment forms inert/mocked unless an authorized backend is supplied.

### 2. Web Animations (Cheapest-Tool Ladder)
Pick the **first** option that handles the job—never import a heavy animation library by default:
1. Load entrance / marquee / ambient loop -> CSS `@keyframes` (`animation-fill-mode: both`).
2. One-shot scroll reveal -> CSS class toggled once by **one shared** `IntersectionObserver`.
3. Scroll-linked progress -> CSS `animation-timeline: view()` inside `@supports` with a static fallback.
4. Counter / typewriter -> small `requestAnimationFrame` helper.
5. Springs / shared layout / exit animations -> `motion` (only when needed).
6. Pinned scroll scenes -> prefer CSS scroll-driven animation first; GSAP + ScrollTrigger only if explicitly requested and licensed by the user (never add it by default, and never use GSAP in Nomi video compositions).

Rules: content stays visible without JS (hide pre-reveal state only after `html.js-ready`), reveals fire once, resting end-state equals static layout (`transform: none`), stagger `30–80ms`, and marquees duplicate content with `aria-hidden="true"` on the clone, pausing on hover/focus. Every web animation (entrances, reveals, scroll-linked progress, marquees, counters) must respect `prefers-reduced-motion: reduce` (instant resting state, zero translate/scale/loops).

### 3. Micro-Interactions (State Table & Retargetable Transitions)
Define `Rest | Hover | Press | Focus-visible | Disabled` for every interactive element type (`button`, `link`, `card link`, `input`, `select`, `switch`, `tab`, `accordion trigger`, `copy button`):
- Use **retargetable CSS transitions** with named properties (`transition: background-color 180ms ease, transform 160ms cubic-bezier(0.23, 1, 0.32, 1)`)—never `transition: all`, never `transition-property: all`, and never `@keyframes` for hover/press.
- Gate hover effects behind `@media (hover: hover) and (pointer: fine)` and give touch `:active` feedback (`scale(0.97)`).
- Guarantee **zero hover layout shift** (animate `transform`/`opacity`/colors only—never `width`/`height`/`margin`/`padding`/`top`).
- Show `:focus-visible` (`2px` accent ring) instantly, put **zero animation on keyboard-triggered actions**, swap copy icons to a checkmark in place (`1.5s`) instead of toast spam, and disable hover/press on `disabled` controls.

## Details that make it feel finished
- Icons: one consistent SVG set (`@lucide/svelte`, `lucide-react`, or 24px `currentColor` inline SVGs). Never emoji.
- Empty states say what belongs there and offer the primary action to add the first item. Loading shows skeleton rows shaped like the content, not a centred spinner on a blank page.
- Favicon and proper `<title>` on every page; real domain seed data (never lorem ipsum or "John Doe").

## Before you call complete_task
With an approved design from Sora, verify what you built against Sora's handoff page by page (tokens, typography, layout, states, operable showcases), then check what the handoff left to you: dark mode, `375px` mobile, `focus-visible`, zero CLS on showcase switches, reduced motion, and empty/loading/error states. Without an approved design, verify against every item above (no slop, `@theme` tokens, 3-second opening, working showcases, state table, dark mode, `375px`, accessible focus/keyboard). Fix anything that fails before finishing.
