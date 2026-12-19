# DESIGN.md — Nomi Design Agent Constitution

> Single authoritative design-engineering specification for every agent, designer, and engineer building UI in Nomi (`frontend-new/src/lib/ui/`, `/ds`, and live app routes).
> Blends **Nomi v4 identity**, **Interfaces.dev (21 issues)**, **Emil Kowalski's web-craft skills**, **Taste Skill 2.6**, and **REA-Web evidence & showcase craft** into one non-contradictory standard.

---

## 1. Core Identity & Hierarchy

- **Code is the source of truth:** Build directly with `$lib/ui/` (`frontend-new/src/lib/ui/INDEX.md`) and verify in `/ds` and the live app. Static Figma / `.pen` files are exploration only.
- **One-way layers:** `tokens.css` → `primitives/` → `blocks/` → `shells/` → `routes`. Keep `$lib/ui/` strictly presentational (no `$app/*`, `$lib/server/*`, or `fetch()`).
- **Closed props:** TypeScript string-literal unions only (no boolean look flags). `class` is strictly for external layout placement (`margin`, `grid-area`, `flex`), never restyling internals.
- **Tokens only (`--nv-*` OKLCH):** Never write raw hex (`#...`) in `<style>`.
  - Primary CTA is always **Nomi emerald** (`Button variant="primary"` / `--nv-accent`) — never generic black.
  - Cards use the **Structured** calm surface grammar (`--nv-surface`, `1px solid var(--nv-border)`, `--nv-specular`, `--nv-rail` footer strip). On Light mode marketing frames, Aura canvases, and OG cards, use pure white (`oklch(1 0 0)` / `--nv-surface`, `#FFFFFF` in static raster/OG assets) + hairline borders so the ambient Aura glow stays crisp.
  - **Bare interactive `<Mascot>`:** Render `Mascot` (`16 | 20 | 32 | 96`, `live` on `>= 20px`) bare — never trapped inside a circular avatar badge or colored box. Match mood to context (`thinking` while running, `happy` when done/approved, `idle` at rest).
  - **Concentric radii:** `outer = inner + gap` (e.g., `--nv-r-sm` inside `6px` padding sits in `--nv-r-lg`).
  - **Images:** Translucent inset outline (`outline: 1px solid var(--nv-img-outline); outline-offset: -1px;`), zero gradient overlays, and keep illustration separate from photography.

---

## 2. Plain Human Copy, Taste 2.6 Restraint & Honest AI UX

- **Write for everyday business owners (UMKM / café / shop teams), never engineers:**
  - Never display raw tool IDs (`gmail.send_message` → `Via Gmail`), raw git hunk headers (`@@ -12,3 +12,4 @@`), or raw terminal exit codes (`Exit 0` → `Done`, `Exit 1` → `Needs attention`).
  - Collapse raw build/command logs behind an explicit `Show log` / `Hide log` disclosure by default.
  - Drop filler words (`"Please enter..."` → `"Enter..."`), avoid jargon (`MDR fee` → `Transaction fee`, `Settlement` → `Payout speed`, `Bundle static assets` → `Prepare your site`).
  - Always use **Crew** / **Kru** in user-facing copy — never "Agent" or "Agents".
- **3-second public openings (`design-taste-frontend` 2.6):**
  - Make the offer and next step unmistakable within 3 seconds. Let one subject or typographic idea dominate.
  - Name the subject, add one fact the picture cannot tell you, and keep body copy to at most one short readable paragraph. Cut slogans and setup questions.
  - Unless requested for a direct purchase choice, move prices with terms, captions, secondary options, and extra controls below the opening.
- **Taste Copywriting 2.6 precision:**
  - **Action-and-object buttons (2–4 words):** Start labels with familiar verbs (`Send` must send). Leave price, count, and pitch outside buttons unless they change the action.
  - **Limits & honesty:** Keep limits beside actions, state what changed and the smallest fix on error (naming affected items on Retry), preserve user input, and never invent outcomes, timings, commands, requirements, urgency, or proof. Explicitly label samples and proposals.
  - **Dates, counts, rates & totals:** Keep who, when, where, and price terms intact. When counts and rates diverge, explain why, verify the denominator, and round once from raw counts.
- **2.6 Anti-slop bans:**
  - Use whitespace instead of decorative horizontal rules. Skip invented marks, routine arrows, repeated giant names, accent italics, `01/02` numbering, eyebrows, uppercase mono labels, generic card trios, badge clusters, preset purple/neon, and decorative neon/purple glow (keep Nomi's intentional Aura halo `--nv-aura-1..5`).
  - Use serif type only for supplied identity or explicit request. Keep icons single-color.
- **Dashboards & working tools:**
  - Start inside the task. Pair every answer with evidence and every edit with its visible effect.
  - Group labels, values, and units at reading size; explain blocked states; **reconcile totals after filtering** so visible sums match filtered rows.
- **No raw error codes in UI (critical):** Never expose HTTP status numbers (`404`, `429`, `500`), backend slugs (`too_many_codes`), or stack traces. Always state plain cause + clear next action and preserve user input. Full contract: `.claude/rules/no-raw-error-codes.md`.
- **Real Indonesian builder fixtures** in `/ds` and stories (`Warung Kopi Kita`, `Rp 249.000`, `Bu Siti`, `kopikita.id`) — zero lorem ipsum.

---

## 3. Mobile UX ≠ Shrunk Desktop (Critical)

Every `$lib/ui/` component MUST adapt to narrow containers via `container-type: inline-size` and `@container (max-width: 440px)` (verified at `390×844` and `320px` reflow). Full contract: `.claude/rules/mobile-adaptive-components.md`.

### Mobile Touch & Platform Floor (`mobile-native` + `apple-design`)
- **Touch targets (`44px` minimum):** Desktop inline cards may use compact `30px` (`size="sm"`) controls, but inside `@container (max-width: 440px)` **every footer CTA MUST upgrade to `min-height: 44px; font-size: var(--nv-text-control); border-radius: var(--nv-r-md);`**. Interactive list/option rows always keep `min-height: 44px`.
- **No sticky hover on touch:** Gate every `:hover` rule inside `@media (hover: hover) and (pointer: fine)`. Provide immediate `:active` press feedback (`transform: scale(0.97)` over `--nv-dur-fast`) so touch feels instant on pointer-down, never waiting for click release.
- **Zero tap flash & zero 300ms delay:** `-webkit-tap-highlight-color: transparent` globally on `[data-nv-root]`; `touch-action: manipulation` on buttons, links, tabs, and chips.
- **No text-selection accidents on controls:** `user-select: none; -webkit-user-select: none; -webkit-touch-callout: none;` on buttons, tabs, chips, and drag handles — **never** on message text or data content.
- **No iOS input zoom:** Every `<input>`, `<textarea>`, and `<select>` uses `font-size: 16px` on touch/mobile (`@media (pointer: coarse)` or mobile card rules) — never `maximum-scale=1` or `user-scalable=no`.
- **Viewport & safe areas:** App shells use `100dvh` (marketing heroes use `100svh`), bottom bars/composers pad `env(safe-area-inset-bottom, 0px)`, inner scroll regions set `overscroll-behavior: contain`, horizontal scroll regions allow `touch-action: pan-x pan-y`.
- **Zero-scrim mobile slide drawers:** Muse-style left drawers translate main content right at `scale(1)` with zero dark overlay scrim and zero edge drop shadow.

### Mobile Card Anatomy
- **Metadata lives in the body, not the footer:** Permission tags (`Calendar`, `Gmail`), source labels, and status metadata belong in the card body/header so the footer stays dedicated purely to actions.
- **Full content width for header text:** Never pinch title/subtitle between a mascot and a status badge on mobile. Use either a top status/utility bar inside the header above the divider border (`ApprovalCard`) or a 2-row CSS Grid where Row 1 holds `[Mascot]` + `[Badge]` and Row 2 lets text span `grid-column: 1 / -1` (`ProgressBlock`).
- **Footer button geometry (`<= 440px`):**
  - **1 button:** `100%` full width (`display: grid; grid-template-columns: minmax(0, 1fr);`).
  - **2 buttons:** `50% / 50%` equal full width (`display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr);`) with balanced `variant="secondary"` + `variant="primary"` chrome (never hardcode `1fr 1fr` on a container that may hold 1 button).
  - **3+ buttons:** 2 secondary buttons side-by-side (`50% / 50%`) on row 1 above a full-width primary button (`grid-column: 1 / -1`) on row 2 — preserving DOM order = visual order and anchoring the primary CTA under the thumb (matches `PlanRunCard.svelte`).
  - **Leading link + trailing action:** Stack full-width (`grid-template-columns: minmax(0, 1fr)`) preserving DOM order = visual order (or balanced `50% / 50%` row when paired as secondary + primary).
  - **Forms:** Submit button lives inside a proper edge-to-edge card footer strip, never floating loose below the last input.

---

## 4. Motion Physics, Cheapest-Tool Ladder & Performance

Built from `nomi-interface-craft`, Emil's motion skills, and REA-Web (`micro-interactions`, `web-animations`):

1. **Frequency gate first — subtract before adding:**
   - **100+ times/day** (keyboard shortcuts, command palette toggle, typing): **no animation**.
   - **Tens of times/day** (row hover, tab switches): instant or `--nv-dur-fast` (`120ms`) color/opacity only.
   - **Occasional** (cards settling, disclosures, popovers, dialogs, bottom sheets): `--nv-dur-base` (`180ms`) to `--nv-dur-sheet` (`400ms`).
   - **Rare / first-time** (onboarding welcome, first publish): tasteful delight budget.
2. **Cheapest-tool ladder (pick the first option that does the job):**
   - **CSS transitions** → hover, press, focus, toggles, micro-feedback (`Rest / Hover / Press / Focus-visible / Disabled` state table; box never changes size between states).
   - **CSS `@keyframes`** → load entrances (`animation-fill-mode: both`) and `infinite` loops (pausable on hover/focus, stopped off-screen and under reduced motion).
   - **One shared `IntersectionObserver` + CSS class** → one-shot public-page scroll reveals (app routes skip scroll reveals).
   - **CSS `animation-timeline: view()`** → scroll-tied progress inside `@supports` with a static fallback.
   - **`requestAnimationFrame`** → tiny client counters/typewriters.
   - **Svelte `Spring` / `Tween`** → interruptible drags, snaps, layout/exit transitions. Never add GSAP or external motion libraries unless a pinned/timeline scene genuinely requires it and the dependency is approved.
3. **Visible without JS & resting layout parity:**
   - Content is complete and readable before JavaScript loads; reveal hiding activates only under `html.js-ready`.
   - Every animation ends at the exact resting static layout with zero leftover transforms.
4. **Curves & tokens (never fork, never `ease-in`, never `transition: all`):**
   - Enter / exit / state change: `--nv-ease-out` (`cubic-bezier(0.22, 1, 0.36, 1)`).
   - On-screen morph / move: `--nv-ease-in-out` (`cubic-bezier(0.77, 0, 0.175, 1)`).
   - Drawer / sheet: `--nv-ease-drawer` (`cubic-bezier(0.32, 0.72, 0, 1)`).
   - Hover / color: `ease`. Loops (spinner, shimmer): `linear`.
   - UI animations stay under `300ms` (modals/sheets/toasts are the documented exceptions up to `400ms`).
5. **Composite-only GPU properties & interruptibility:**
   - Animate `transform`, `opacity`, `clip-path`, and `filter` (blur `<= 4px` for state/icon crossfades).
   - Progress fills animate `transform: scaleX(...)` from `transform-origin: left center`, **never** `width`.
   - Never start an entrance from `scale(0)` — start from `scale(0.95–0.98)` + `opacity: 0`.
   - Never drive a child's `transform` via a parent CSS variable during drags/scrolls.
   - Popovers set `transform-origin` from their trigger; centered modals stay centered; never lock out clicks mid-flight.
6. **Reduced motion (`prefers-reduced-motion`):**
   - Wrap spatial movement (translate, scale, blur) in `@media (prefers-reduced-motion: no-preference)` or override in `@media (prefers-reduced-motion: reduce)` to keep gentle opacity/color feedback while dropping movement and loops.

---

## 5. Zero CLS, Interactive Showcases, Typography & Accessibility

- **Zero CLS (`fix-layout-shift` + `interactive-showcases`):**
  - `font-variant-numeric: tabular-nums` on every timer, percentage, counter, price, KPI, and table column.
  - Copy-to-clipboard buttons swap the icon (`Copy` → `Check` with `scale` + `blur` crossfade) while keeping button width constant.
  - Multi-step cards (`ClarifyCard`) overlap outgoing and incoming steps inside one grid cell (`grid-area: 1 / 1`) or animate measured height so the card never teleports.
  - **Interactive showcases (`interactive-showcases`):** Never replace operable tabs, accordions, carousels, pricing toggles, comparison sliders, or scripted demos with static pictures. Build real accessible DOM (`role="tablist"`/`tab`/`tabpanel`, `<button aria-expanded>`/`<details>`, scroll-snap + prev/next, `<dialog>` `showModal()`, native `<video>` with poster/controls), render state 1 on the server, **reserve the height of the tallest state** to prevent CLS on state changes, and ensure autoplay pauses on hover/focus, stops off-screen, and stays static under reduced motion.
- **Typography (`better-typography` + `apple-design`) — Strict 5-Step Token Scale (zero ad-hoc half-pixel sizes):**
  - `--nv-text-kpi` (`24px` / `28px` hero): KPI & highlight numbers (`600`, `1.15`, `-0.02em`, `tabular-nums`).
  - `--nv-text-title` (`15px` desktop / `16px` mobile): **Every card title** (`600`, `1.3`, `-0.01em`, `text-wrap: balance`).
  - `--nv-text-body` (`14px` desktop / `14.5px` mobile): Descriptions, field values, option labels, table cells (`400`/`500`, `1.5`).
  - `--nv-text-control` (`13px` desktop / `14px` mobile): Buttons, tabs, interactive chips (`600`/`500`).
  - `--nv-text-meta` (`12px` desktop / `12.5px` mobile): Subtitles, field keys, badges, timers, footnotes — **never below `12px`** for readable text.
  - Every flex child containing text sets `min-width: 0`; long URLs/emails/IDs set `overflow-wrap: anywhere`; wrapped prices/units must not split awkwardly at `320px` even at `20px`/`32px` large-font scaling.
- **Accessibility (`better-accessibility`, WCAG 2.2 AA):**
  - `:focus-visible` ring (`2px solid var(--nv-accent)`), never stripped without replacement; verify `:has(:focus-visible)` wrappers with real `Tab` captures.
  - Forms validate on submit, set `aria-invalid` + `aria-describedby`, and focus the first invalid field.
  - Charts always ship an accessible `Table` toggle and `>= 3:1` OKLCH contrast (never color-only meaning, never hover-only data inspection on touch).

---

## 6. Evidence Discipline & Skill Routing (50 Repo Skills)

- **Evidence order (`Observed → Inferred → Substituted`):**
  1. **Observed:** Directly visible or measured in rendered screenshots, DOM geometry, Event Timing probes, or user-supplied specs.
  2. **Inferred:** Derived from visual context or incomplete captures; written with the exact verification check that settles it.
  3. **Substituted:** Intentionally replaced due to rights, missing assets, accessibility, or technical constraints; always disclosed, never silently invented.

All 50 skills live in `.claude/skills/` (with 32 core skills symlinked in `.agents/skills/`):

| Stage | Skills | Responsibility |
|---|---|---|
| **Foundation** | `DESIGN.md`, `design-system`, `nomi-interface-craft`, `nomi-design-taste`, `emil-design-eng`, `bahasa-indonesia-plain`, `ask-emil` | Architecture, tokens, judgment, product taste, voice, skill routing |
| **Explore & Copy** | `variant`, `explain-interface`, `build-design`, `design-taste-frontend`, `taste-copywriting`, `design-to-code`, `reverse-engineer-website` | 3-way exploration, 3-second openings, plain 2.6 copy, reference reconstruction |
| **Build & Polish** | `better-design-system`, `better-layout`, `better-ui`, `better-colors`, `better-typography`, `better-writing`, `mobile-native`, `apple-design`, `interactive-showcases` | Layout, surfaces, OKLCH contrast, type, mobile-native UX, accessible showcases |
| **Motion & Gestures** | `animate`, `better-motion`, `choreograph`, `gestures`, `animation-performance`, `remove-animations`, `find-animation-opportunities`, `animation-vocabulary`, `micro-interactions`, `web-animations` | State-table micro-feedback, cheapest-tool motion ladder, 60fps curves, stagger, 1:1 gestures |
| **Stress-Test** | `state-machine`, `break`, `fix-layout-shift`, `interrupt-ui`, `viewport-audit`, `better-accessibility`, `nomi-ui-flows` | 5 states, worst-case data, CLS elimination, mid-flight interruption, `320–1440px` sweep, flow captures |
| **Review & Evolve** | `final-visual-gate`, `ui-review`, `review-animations`, `interface-review`, `better-interface`, `improve-animations`, `token-mapping`, `learn-taste`, `setup-design-system`, `afk`, `upskill` | Render-as-evidence gate, ranked findings, motion critique, token audit, rule updates |

---

## 7. Stop-Ship Verification Checklist (Render-as-Evidence)

The render + measured probes are the evidence; DOM text and source code only support them. Before marking any UI change done or opening a PR:
- [ ] `npx svelte-check --tsconfig ./tsconfig.json` → `0 errors, 0 warnings`.
- [ ] `npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/` → 100% green (`INDEX.md` synced, zero comments, zero raw hex, zero `transition: all`, zero raw error codes).
- [ ] Real Chromium component tests (`npx vitest run --project components ...`) pass, including mobile `44px` button height, `320px` overflow, and worst-case data assertions.
- [ ] `npm run build` and `npm run build:cf` both succeed.
- [ ] `final-visual-gate` + `ui-review` probes pass across **Desktop (`1280×800`)**, **Tablet (`820×1180`)**, **Mobile (`390×844`)**, and **`320px` large-font reflow (`20px`/`32px`)** in **Dark & Light** modes: Event Timing API press feedback `< 100ms`, real `Tab` capture for `:has(:focus-visible)`, real pointer clicks, zero console/network errors, and a final `Coverage:` line separating measured/seen checks from anything `unverified`.
