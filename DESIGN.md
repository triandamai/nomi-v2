# DESIGN.md — Nomi Design Agent Constitution

> Single authoritative design-engineering specification for every agent, designer, and engineer building UI in Nomi (`frontend-new/src/lib/ui/`, `/ds`, and live app routes).
> Blends **Nomi v4 identity**, **Interfaces.dev (21 issues)**, and **Emil Kowalski's design engineering philosophy** into one non-contradictory standard.

---

## 1. Core Identity & Hierarchy

- **Code is the source of truth:** Build directly with `$lib/ui/` (`frontend-new/src/lib/ui/INDEX.md`) and verify in `/ds` and the live app. Static Figma / `.pen` files are exploration only.
- **One-way layers:** `tokens.css` → `primitives/` → `blocks/` → `shells/` → `routes`. Keep `$lib/ui/` strictly presentational (no `$app/*`, `$lib/server/*`, or `fetch()`).
- **Closed props:** TypeScript string-literal unions only (no boolean look flags). `class` is strictly for external layout placement (`margin`, `grid-area`, `flex`), never restyling internals.
- **Tokens only (`--nv-*` OKLCH):** Never write raw hex (`#...`) in `<style>`.
  - Primary CTA is always **Nomi emerald** (`Button variant="primary"` / `--nv-accent`) — never generic black.
  - Cards use the **Structured** calm surface grammar (`--nv-surface`, `1px solid var(--nv-border)`, `--nv-specular`, `--nv-rail` footer strip).
  - **Bare interactive `<Mascot>`:** Render `Mascot` (`16 | 20 | 32 | 96`, `live` on `>= 20px`) bare — never trapped inside a circular avatar badge or colored box. Match mood to context (`thinking` while running, `happy` when done/approved, `idle` at rest).
  - **Concentric radii:** `outer = inner + gap` (e.g., `--nv-r-sm` inside `6px` padding sits in `--nv-r-lg`).
  - **Images:** Translucent inset outline (`outline: 1px solid var(--nv-img-outline); outline-offset: -1px;`), zero gradient overlays.

---

## 2. Plain Human Copy & Honest AI UX

- **Write for everyday business owners (UMKM / café / shop teams), never engineers:**
  - Never display raw tool IDs (`gmail.send_message` → `Via Gmail`), raw git hunk headers (`@@ -12,3 +12,4 @@`), or raw terminal exit codes (`Exit 0` → `Done`, `Exit 1` → `Needs attention`).
  - Collapse raw build/command logs behind an explicit `Show log` / `Hide log` disclosure by default.
  - Drop filler words (`"Please enter..."` → `"Enter..."`), avoid jargon (`MDR fee` → `Transaction fee`, `Settlement` → `Payout speed`, `Bundle static assets` → `Prepare your site`).
- **No raw error codes in UI (critical):** Never expose HTTP status numbers (`404`, `429`, `500`), backend slugs (`too_many_codes`), or stack traces. Always state plain cause + clear next action and preserve user input. Full contract: `.agents/rules/no-raw-error-codes.md`.
- **Real Indonesian builder fixtures** in `/ds` and stories (`Warung Kopi Kita`, `Rp 249.000`, `Bu Siti`, `kopikita.id`) — zero lorem ipsum.

---

## 3. Mobile UX ≠ Shrunk Desktop (Critical)

Every `$lib/ui/` component MUST adapt to narrow containers via `container-type: inline-size` and `@container (max-width: 440px)` (verified at `390×844` and `320px` reflow). Full contract: `.agents/rules/mobile-adaptive-components.md`.

### Mobile Touch & Platform Floor (`mobile-native` + `apple-design`)
- **Touch targets (`44px` minimum):** Desktop inline cards may use compact `30px` (`size="sm"`) controls, but inside `@container (max-width: 440px)` **every footer CTA MUST upgrade to `min-height: 44px; font-size: 13.5px; border-radius: var(--nv-r-md);`**. Interactive list/option rows always keep `min-height: 44px`.
- **No sticky hover on touch:** Gate every `:hover` rule inside `@media (hover: hover) and (pointer: fine)`. Provide immediate `:active` press feedback (`transform: scale(0.97)` over `--nv-dur-fast`) so touch feels instant on pointer-down, never waiting for click release.
- **Zero tap flash & zero 300ms delay:** `-webkit-tap-highlight-color: transparent` globally on `[data-nv-root]`; `touch-action: manipulation` on buttons, links, tabs, and chips.
- **No text-selection accidents on controls:** `user-select: none; -webkit-user-select: none; -webkit-touch-callout: none;` on buttons, tabs, chips, and drag handles — **never** on message text or data content.
- **No iOS input zoom:** Every `<input>`, `<textarea>`, and `<select>` uses `font-size: 16px` on touch/mobile (`@media (pointer: coarse)` or mobile card rules) — never `maximum-scale=1` or `user-scalable=no`.
- **Viewport & safe areas:** App shells use `100dvh` (marketing heroes use `100svh`), bottom bars/composers pad `env(safe-area-inset-bottom, 0px)`, inner scroll regions set `overscroll-behavior: contain`, horizontal scroll regions allow `touch-action: pan-x pan-y`.

### Mobile Card Anatomy
- **Metadata lives in the body, not the footer:** Permission tags (`Calendar`, `Gmail`), source labels, and status metadata belong in the card body/header so the footer stays dedicated purely to actions.
- **Full content width for header text:** Never pinch title/subtitle between a mascot and a status badge on mobile. Use either a top status/utility bar inside the header above the divider border (`ApprovalCard`) or a 2-row CSS Grid where Row 1 holds `[Mascot]` + `[Badge]` and Row 2 lets text span `grid-column: 1 / -1` (`ProgressBlock`).
- **Footer button geometry (`<= 440px`):**
  - **1 button:** `100%` full width (`display: grid; grid-template-columns: minmax(0, 1fr);`).
  - **2 buttons:** `50% / 50%` equal full width (`display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr);`) with balanced `variant="secondary"` + `variant="primary"` chrome (never hardcode `1fr 1fr` on a container that may hold 1 button).
  - **3+ buttons:** Thumb-priority vertical stack (`Primary → Secondary → Ghost` via `flex-direction: column-reverse; align-items: stretch;`).
  - **Leading link + trailing action:** Stack full-width (`flex-direction: column-reverse; align-items: stretch;`) with primary action on top and link cleanly centered below.
  - **Forms:** Submit button lives inside a proper edge-to-edge card footer strip, never floating loose below the last input.

---

## 4. Motion Physics, Interruptibility & Performance

Built from `nomi-interface-craft` + Emil's `animate`, `animation-performance`, `choreograph`, `gestures`, `interrupt-ui`, and `remove-animations`:

1. **Frequency gate first — subtract before adding:**
   - **100+ times/day** (keyboard shortcuts, command palette toggle, typing): **no animation**.
   - **Tens of times/day** (row hover, tab switches): instant or `--nv-dur-fast` (`120ms`) color/opacity only.
   - **Occasional** (cards settling, disclosures, popovers, dialogs, bottom sheets): `--nv-dur-base` (`180ms`) to `--nv-dur-sheet` (`400ms`).
   - **Rare / first-time** (onboarding welcome, first publish): tasteful delight budget.
2. **Curves & tokens (never fork, never `ease-in`, never `transition: all`):**
   - Enter / exit / state change: `--nv-ease-out` (`cubic-bezier(0.22, 1, 0.36, 1)`).
   - On-screen morph / move: `--nv-ease-in-out` (`cubic-bezier(0.77, 0, 0.175, 1)`).
   - Drawer / sheet: `--nv-ease-drawer` (`cubic-bezier(0.32, 0.72, 0, 1)`).
   - Hover / color: `ease`. Loops (spinner, shimmer): `linear`.
   - UI animations stay under `300ms` (modals/sheets/toasts are the documented exceptions up to `400ms`).
3. **Composite-only GPU properties:**
   - Animate `transform`, `opacity`, `clip-path`, and `filter` (blur `<= 4px` for state/icon crossfades).
   - Progress fills animate `transform: scaleX(...)` from `transform-origin: left center`, **never** `width`.
   - Never start an entrance from `scale(0)` — start from `scale(0.95–0.98)` + `opacity: 0`.
   - Never drive a child's `transform` via a parent CSS variable during drags/scrolls.
   - Popovers set `transform-origin` from their trigger; centered modals stay centered.
4. **Interruptible by default:**
   - Use CSS transitions, Svelte two-way transitions, or `Spring` for anything a user can rapidly click, toggle, or drag. Reserve `@keyframes` strictly for non-interactive one-shot or continuous loops.
   - Never lock out clicks while a transition is in flight.
5. **Reduced motion (`prefers-reduced-motion`):**
   - Wrap spatial movement (translate, scale, blur) in `@media (prefers-reduced-motion: no-preference)` or override in `@media (prefers-reduced-motion: reduce)` to keep gentle opacity/color feedback while dropping movement and loops.

---

## 5. Zero Layout Shift, Typography & Accessibility

- **Zero CLS (`fix-layout-shift`):**
  - `font-variant-numeric: tabular-nums` on every timer, percentage, counter, price, KPI, and table column.
  - Copy-to-clipboard buttons swap the icon (`Copy` → `Check` with `scale` + `blur` crossfade) while keeping button width constant (no horizontal jump!).
  - Multi-step cards (`ClarifyCard`) overlap outgoing and incoming steps inside one grid cell (`grid-area: 1 / 1`) or animate measured height so the card never teleports.
  - Disclosures (`Show log`, `Read transcript`, `Memory`) transition smoothly without breaking scroll anchors.
- **Typography (`better-typography` + `nomi-minimal-taste`) — One Typeface, Three Sizes, No Bold, No Serif in Product:**
  - **One product typeface:** `--nv-font-sans` (`Geist Variable`) across all product UI. Keep serif fonts out of the product; reserve `--nv-font-mono` strictly for code and SQL editors.
  - **Three sizes only:**
    - `--nv-text-lg` (`18px`, aliased by `--nv-text-kpi`): Page/view titles and hero KPI numbers (`500`, `1.2`, `-0.015em`, `tabular-nums`).
    - `--nv-text-md` (`14px`, aliased by `--nv-text-title`, `--nv-text-body`, `--nv-text-control`): Card titles, body text, buttons, tabs, inputs (`400` body / `500` titles & controls, `1.45`).
    - `--nv-text-sm` (`12px`, aliased by `--nv-text-meta`): Secondary metadata, timestamps, badges, hints — never below `12px` for readable text.
  - **No bold font weight:** Cap product UI at `--nv-weight-regular` (`400`) and `--nv-weight-medium` (`500`). Never use `600`, `700`, or `800`.
  - **Delete clutter:** Cut redundant subtitles, uppercase eyebrows (`text-transform: uppercase`), redundant section labels, middle dots (`·` — use clean flex `gap`), and arrow symbols (`→`, `↗`, `←`) in buttons/links.
  - **More neutrals, less purple:** Keep surfaces neutral with Nomi emerald (`--nv-accent`) for primary action and live status; avoid decorative purple/violet accents.
  - **One icon set & semantic tokens:** Route all UI icons through one unified icon wrapper (`Icon.svelte`) and name every token for what it does.
  - Every flex child containing text sets `min-width: 0`; long URLs/emails/IDs set `overflow-wrap: anywhere`.
- **Accessibility (`better-accessibility`, WCAG 2.2 AA):**
  - `:focus-visible` ring (`2px solid var(--nv-accent)`), never stripped without replacement.
  - Forms validate on submit, set `aria-invalid` + `aria-describedby`, and focus the first invalid field.
  - Charts always ship an accessible `Table` toggle and `>= 3:1` OKLCH contrast (never color-only meaning, never hover-only data inspection on touch).

---

## 6. Blended Skill Routing (38 Repo Skills)

All 38 skills live in `.claude/skills/` and are symlinked in `.agents/skills/`:

| Stage | Skills | Responsibility |
|---|---|---|
| **Foundation** | `DESIGN.md`, `design-system`, `nomi-interface-craft`, `emil-design-eng`, `bahasa-indonesia-plain`, `ask-emil` | Architecture, tokens, judgment, voice, skill routing |
| **Explore** | `/variant`, `/explain-interface`, `build-design` | 3-way structural exploration, reverse-engineering, Figma/image to `$lib/ui/` |
| **Build & Polish** | `better-design-system`, `better-layout`, `better-ui`, `better-colors`, `better-typography`, `better-writing`, `mobile-native`, `apple-design` | Layout, surfaces, OKLCH contrast, type, plain copy, mobile-native UX |
| **Motion & Gestures** | `animate`, `better-motion`, `choreograph`, `gestures`, `animation-performance`, `remove-animations`, `find-animation-opportunities`, `animation-vocabulary` | Motion decisions, 60fps composite curves, stagger, 1:1 gestures, subtraction |
| **Stress-Test** | `/state-machine`, `/break`, `fix-layout-shift`, `interrupt-ui`, `/viewport-audit`, `better-accessibility` | 5 states, worst-case data, CLS elimination, mid-flight interruption, `320–1440px` sweep, WCAG 2.2 |
| **Review & Evolve** | `review-animations`, `/interface-review`, `better-interface`, `improve-animations`, `learn-taste`, `setup-design-system`, `/afk`, `/upskill` | Diff audits, motion critique, turning repeat corrections into permanent rules |

---

## 7. Stop-Ship Verification Checklist

Before marking any UI change done or opening a PR:
- [ ] `npx svelte-check --tsconfig ./tsconfig.json` → `0 errors, 0 warnings`.
- [ ] `npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/` → 100% green (`INDEX.md` synced, zero comments, zero raw hex, zero `transition: all`, zero raw error codes).
- [ ] Real Chromium component tests (`npx vitest run --project components ...`) pass, including mobile `44px` button height, `320px` overflow, and worst-case data assertions.
- [ ] `npm run build` and `npm run build:cf` both succeed.
- [ ] Playwright screenshots visually inspected at **Desktop (`1280×900`)**, **Tablet (`820×1180`)**, and **Mobile (`390×844` + `320px`)** in **Dark & Light** modes, with **Seen running** vs **Unverified** clearly separated in the report.
