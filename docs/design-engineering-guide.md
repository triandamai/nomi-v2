# Nomi Design Engineering Playbook (Zero-to-PR)

Code is the single source of truth, and `/flows` documents real shipped UI using **Playwright-captured Dark & Light WebP screenshots** paired with lightweight `.flow.json` manifests (zero hand-drawn `.pen` files under `docs/ux/flows/`): build production UI with the live component library (`frontend-new/src/lib/ui/`), run `npm run flows:snap` to capture live screenshots into `docs/ux/flows/captures/` and update `docs/ux/flows/<ID>-<slug>.flow.json`, and verify visually across **Nomi Flows (`/flows`)**, the **Design System Portal (`/ds`)**, and the live app routes.

This guide takes any **Designer** or **Design Engineer** from a fresh laptop to merging a green PR on either a **Page Flow** or the **Nomi Design System v4**, with zero manual agent setup.

---

## Part 1 — Zero Setup (First-Time Laptop & New Agent, ~5 min)

### 1. Install prerequisites
- **Git** (`git --version`)
- **Node.js v22+** (`node -v`)
- **GitHub CLI** (`brew install gh && gh auth login`)
- **Editor / AI Agent** (Antigravity, Claude Code, Cursor, or Codex)

### 2. Clone and run the 1-command bootstrap
```bash
git clone https://github.com/triandamai/nomi-v2.git
cd nomi-v2
./scripts/bootstrap-designer.sh
```

`bootstrap-designer.sh` automatically:
1. Wires `git config core.hooksPath .githooks` (enforces **zero AI attribution** on every commit locally).
2. Verifies Node.js, GitHub CLI auth, and all **50 pre-bundled repo skills**.
3. Installs `frontend-new` dependencies (`npm ci`) if missing.
4. Prints your active staging branch (`staging/0.1.xx`) and live URLs.

### 3. Start the live dev server and open your two canvases
```bash
cd frontend-new
npm run dev
```
- **Screenshot-Captured Flow Book:** `http://localhost:5175/flows` — inspect every user story's live-captured Dark & Light screenshots, click elements in **Dev Mode** for `$lib/ui` component specs, `--nv-*` color tokens, and Figma-style spacing redlines, trace connected orthogonal flow arrows, compare live routes via iframe sync, and edit/save `.flow.json` manifests directly back to `docs/ux/flows/`. Refresh captures anytime with `cd frontend-new && npm run build && npm run flows:snap`.
- **Design System Portal:** `http://localhost:5175/ds` — inspect all primitives, UI blocks, and shells interactively with a live `Desktop | Tablet | Mobile` viewport frame switcher, `Dark / Light / System` toggle, `Search ⌘K`, and `Show code` / `Copy code`.

### 4. Zero-setup for any new AI agent
Opening `nomi-v2` in **Antigravity, Claude Code, Cursor, or Codex** works out of the box with zero extra downloads:
- **Root rules:** `AGENTS.md` and `CLAUDE.md` (`@AGENTS.md`) load automatically on turn 1.
- **Pre-bundled skills:** All 50 canonical skills live in `.claude/skills/` (with 32 core skills symlinked into `.agents/skills/`), so every agent sees the repo skill suite immediately.
- **Session & edit guards:** `.claude/hooks/session-start.sh` wires `.githooks` and prints the active staging base; `.claude/hooks/design-guard.sh` nudges on `INDEX.md` sync, presentational boundaries, raw hex, `transition: all`, and OTP input semantics after UI edits without blocking iteration.
- **Zero AI attribution (enforced everywhere):** `.claude/settings.json` sets `"attribution": { "commit": "", "pr": "", "sessionUrl": false }` and `"includeCoAuthoredBy": false`; `.githooks/commit-msg` rejects commits locally; `.github/workflows/no-ai-attribution.yml` blocks PRs in CI.
- **Optional Portal MCP:** Connect `nomi-portal` (`https://portal.nomi.build/api/mcp`) in your editor if you want automatic Kanban board updates (`nomi_start_task` / `nomi_link_pr`).

---

## Part 2 — How to Use the Bundled Skills

All 50 skills live in `.claude/skills/` (with 32 core skills symlinked into `.agents/skills/`). Read `nomi-interface-craft` before building a screen, form, transition or flow: it holds the judgment calls and v4 motion, form and flow values. They fall into two groups:

1. **Craft & System Skills (auto-triggered or `/skill-name`):** Agents load these automatically when relevant, or you can invoke them explicitly by name (e.g. `/better-layout`, `/better-accessibility`).
2. **Workflow Slash-Command Skills (invoke explicitly with `/skill-name`):** Marked `disable-model-invocation: true` so they only run when you explicitly ask for them (e.g. `/variant`, `/viewport-audit`, `/interface-review`).

### Skill Lookup Table

| Stage | Skill | Mode | When to use it |
|---|---|---|---|
| **Foundation** | `design-system` | Auto | Always-on Nomi DS v4 & v3 rules, OKLCH tokens, responsive contracts, and lint gates |
| **Foundation** | `nomi-ui-flows` | Auto | Screenshot-captured `.flow.json` manifest schema, `npm run flows:snap` Dark/Light WebP captures, connected flow arrows, and `/flows` verification |
| **Foundation** | `nomi-design-taste` | Auto | Product-owner visual taste: pure-white Light Aura frames, zero-scrim slide drawers, Crew/Kru copy, bare mascots, optical centering, and OG card craft |
| **Foundation** | `nomi-interface-craft` | Auto | Judgment and v4 values learned from the Interfaces magazine + Emil craft: when to animate, motion tokens, multi-step flows, sheets, gates, forms, and the hand-off checklist |
| **Foundation** | `emil-design-eng` | Auto | Emil Kowalski's design-engineering philosophy: press/hover physics, popover origins, blur-masked transitions, optical polish, and invisible details |
| **Foundation** | `apple-design` / `mobile-native` | Auto | Fluid physical motion, spring handoff, `44px` touch UX, `100dvh`, safe-area insets, `(hover: hover) and (pointer: fine)` gating, `touch-action`, and `16px` mobile inputs |
| **Foundation** | `ask-emil` / `learn-taste` | Auto | Route to the right craft/motion skill, or turn recurring design corrections into permanent rules in `DESIGN.md` |
| **Explore** | `/explain-interface` | Manual | Reverse-engineer how a live website, visual effect, or interaction works from a URL or screenshot |
| **Explore** | `/reverse-engineer-website` | Auto | Full URL-to-code pipeline (REA-Web): capture a live public site, probe motion/widgets, rebuild with `design-to-code`, visually diff, and verify |
| **Explore** | `/variant` | Manual | Generate 3 distinct UI explorations of a Nomi component or section side-by-side to pick a direction |
| **Explore** | `/build-design` | Auto | Translate a Figma frame or screenshot directly into code using Nomi's `$lib/ui/` tokens & components |
| **Explore** | `/design-to-code` | Auto | Turn screenshots, Figma frames, mockups, or live URLs into responsive, accessible frontend code with font/motion/visual-diff checks |
| **Build** | `/design-taste-frontend` | Auto | Taste Skill 2.6: brief-specific art direction, distinctive landing/product/dashboard composition, plain language, and local responsive browser check |
| **Build** | `/taste-copywriting` | Auto | Write or edit website and interface copy in ordinary, precise language (3-second hero clarity, action-named controls, zero fluff) |
| **Build** | `/better-design-system` | Auto | Structure a new primitive/block: naming, closed TypeScript unions, tokens, `INDEX.md`, and lint rules |
| **Build** | `/better-layout` | Auto | Fix grouping, alignment, reading order, spacing, responsive shells, and text-expansion resilience |
| **Build** | `/better-ui` | Auto | Polish surfaces, border radii, optical alignment, shadows, image outlines, and icon states |
| **Build** | `/better-colors` | Auto | Tune OKLCH semantic tokens, Dark/Light contrast pairs, and soft Nomi Aura surfaces |
| **Build** | `/better-typography` | Auto | Fix type scale, font features (`tabular-nums`), wrapping, truncation, and line length |
| **Build** | `/better-motion` / `animate` / `choreograph` / `gestures` / `animation-performance` / `animation-vocabulary` | Auto | Decide what should move, pick composite-only GPU curves/durations, coordinate staggers/swaps, build 1:1 interruptible drag/sheet gestures, and name motion effects precisely |
| **Build** | `/micro-interactions` / `/web-animations` / `/interactive-showcases` | Auto | Match or build hover/press/focus states (`micro-interactions`), load/scroll motion (`web-animations`), and working DOM tabs/accordions/sliders (`interactive-showcases`) |
| **Stress-Test** | `fix-layout-shift` / `interrupt-ui` | Auto | Hunt & eliminate CLS/numeric width jitter and verify every transition reverses cleanly mid-flight |
| **Review** | `review-animations` / `remove-animations` / `improve-animations` / `find-animation-opportunities` | Auto | Critique motion against Emil's craft bar, subtract unnecessary high-frequency animations, audit motion across a module, or spot purposeful motion gaps |
| **Build** | `/better-writing` / `bahasa-indonesia-plain` | Auto | Tighten labels, empty states, errors, and confirmations to Nomi's honest Indonesian-builder voice (`kamu`, active voice, one idea per sentence) |
| **Stress-Test** | `/state-machine` | Manual | Render every state (Empty, Loading, Error, Populated, Overflow) on a throwaway switcher to inspect |
| **Stress-Test** | `/break` | Manual | Stress-test a component under adversarial edge cases (long names, slow networks, tiny widths) |
| **Stress-Test** | `/viewport-audit` | Manual | Sweep a route from `320px` phone to `1440px` desktop and fix clipping, overflow, or awkward breaks |
| **Stress-Test** | `/better-accessibility` | Auto | Audit & fix WCAG 2.2 AA: keyboard navigation, `:focus-visible`, ARIA, forms, live regions, zoom |
| **Review** | `final-visual-gate` | Auto | Zero-tolerance final QA gate across `1280×800`, `820×1180`, `390×844`, and `320px` (`20px`/`32px` reflow) in Dark & Light modes with live probes and `Coverage:` footer |
| **Review** | `/interface-review` | Manual | Review **only your current branch/PR diff** for introduced UI/UX/a11y regressions before pushing |
| **Review** | `/ui-review` | Auto | Render-first UI/a11y critique across widths with Event Timing probes, ranked into `blocking` / `should-fix` / `note` |
| **Review** | `/better-interface` | Auto | Run a full cross-discipline audit across accessibility, layout, copy, typography, color, UI, motion |
| **Maintain** | `/token-mapping` | Auto | Read-only audit mapping hardcoded CSS/hex/px/shadow values onto Nomi's `--nv-*` OKLCH design tokens |
| **Maintain** | `/setup-design-system` | Auto | Resync `.agents/skills/design-system/SKILL.md` whenever Nomi DS v4 adds new layers or conventions |
| **Automate** | `/afk` | Manual | Let an agent explore, polish, and leave a report on a local branch while you're away |
| **Automate** | `/upskill` | Manual | Study past sessions and propose new hooks, skills, or automations that save team time |

### Copy-Paste Prompt Recipes for Nomi Designers

**1. Exploring a new screen or section from a Figma mockup or screenshot**
> `/build-design` Build this screen using Nomi's `$lib/ui/` primitives and blocks (`frontend-new/src/lib/ui/INDEX.md`). Keep all 5 states (Empty, Loading, Error, Populated, Mobile) and real Indonesian builder fixtures.

**2. Comparing 3 directions before committing to one**
> `/variant` Give me 3 layout directions for the Billing top-up card using our `--nv-*` OKLCH tokens. Keep emerald primary CTAs and no gradients on thumbnails.

**3. Fixing spacing, mobile overflow, or visual polish on a live route**
> `/better-layout` `/better-ui` Fix the spacing and hierarchy on `SettingsView.svelte` across Desktop (`1280×800`), Tablet (`820×1180`), and Mobile (`390×844`).

**4. Checking every state and breaking edge cases**
> `/state-machine` Show all states of `CreditBar` and `PlanCard` (zero balance, low credits, active build, error, long Bahasa Indonesia title).

**5. Full mobile & accessibility sweep before opening a PR**
> `/viewport-audit` `/better-accessibility` Audit `/redesign` from `320px` to `1280px` in Dark & Light modes and fix every overflow, touch target `< 44px`, or contrast issue.

**6. Fast pre-PR diff check**
> `/interface-review` Review my uncommitted changes and current branch diff against Nomi DS v4 and WCAG 2.2 AA before I push.

**7. Art direction & plain copy for a marketing or landing section (Taste Skill 2.6)**
> `/design-taste-frontend` `/taste-copywriting` Design and write the `/welcome` hero and product showcase using Nomi's `--nv-*` OKLCH tokens. Make the offer and primary action clear in 3 seconds with zero buzzwords.

**8. Reconstructing a reference & auditing tokens/renders (REA-Web)**
> `/reverse-engineer-website` `/design-to-code` Study this reference URL, rebuild the layout and interactive tabs (`/interactive-showcases`, `/micro-interactions`) onto `$lib/ui/`, then run `/token-mapping` and `/ui-review` across `390px` and `1280px`.

---

## Part 3 — Non-Negotiable Craft Rules (1-Page Cheat Sheet)

### Visual Identity
- **Tokens only:** Use `--nv-*` OKLCH tokens from `frontend-new/src/lib/ui/tokens.css` (`--nv-bg`, `--nv-rail`, `--nv-surface`, `--nv-accent`, `--nv-warn-badge-bg`, `--nv-aura-1..5`). Zero raw hex (`#...`) in `<style>`. Light-mode Aura/marketing surfaces use pure white `--nv-surface` (`oklch(1 0 0)`) with hairline borders.
- **Primary actions & copy:** Nomi emerald (`Button variant="primary"` / `--nv-accent`) — never generic black primary CTAs. Always use **Crew** / **Kru** in user-facing copy, never "Agent" or "Agents".
- **Bare Mascots & zero-scrim drawers:** Render `Mascot` bare (`16 | 20 | 32 | 96`) — never boxed inside an avatar circle or card. Muse-style mobile slide-push drawers translate content at `scale(1)` with zero dark overlay scrim and zero edge drop shadow.
- **macOS inset stage:** On desktop (`>= 1024px`), keep the `54px` edge-to-edge Spine + `256px` Context Rail + rounded `14px` inset stage (`8px` inset, `--nv-panel-shadow`). On mobile (`< 768px`), go full-bleed (`0px` inset).
- **Thumbnails & Thinking:** Real 16:9 images with translucent `1px` inset outline (`--nv-img-outline`) and zero gradient overlays; borderless text-shimmer `ThinkingTimeline` (no orb spinners).

### Accessibility & Mobile-Critical Floor (WCAG 2.2 AA)
- **Focus:** Every interactive element uses the `2px solid var(--nv-accent)` `:focus-visible` ring (`>= 3:1` contrast). Never strip `outline` without a visible replacement.
- **Touch & Typography:** Mobile touch targets `>= 44px` (pseudo-element hit expansion for compact switches/checkboxes); mobile `<input>`, `<textarea>`, and `<select>` at `>= 16px` (prevents iOS zoom); zero horizontal overflow down to `320px` width.
- **Forms & Live Regions:** Use native `<button>` and `<a>`. Validate on submit with `aria-invalid` and `aria-describedby` (never disabled submits waiting on validity). Use `OtpInput` (`type="text" inputmode="numeric"`), never `type="number"` and never block paste. Mount `Toast` once so `role="status"` exists before messages arrive.
- **Motion:** Guard every animation with `@media (prefers-reduced-motion: reduce)` and list explicit transitioned properties (never `transition: all`).

### Content, Honesty & Code Hygiene
- **Real Indonesian builder data:** Use realistic fixtures (`Warung Kopi Bu Siti`, `Rp 249.000`, `26 Jul 2026`, Budi Santoso) — zero lorem ipsum.
- **Honest AI copy:** Zero "magic" or sparkles clichés; show real tool + target progress, transparent credit cost, and keep Export as easy to find as Upgrade.
- **Zero code comments & zero AI attribution:** No comments inside `.svelte` / `.ts` component code; write Conventional Commits as a human author with zero AI tool/model credits anywhere.

---

## Part 4 — Track A: Contributing a Page Flow PR

Use this track when designing or updating a product screen or user journey.

### 1. Branch from the newest staging branch
```bash
git fetch origin
BASE=$(.github/scripts/pr-base.sh)
git checkout -b feat/kan-XX-short-name "origin/$BASE"
```
*(If using Portal MCP, call `nomi_start_task` first and use the branch name it returns.)*

### 2. Reuse first — check `INDEX.md` and `/ds`
Read `frontend-new/src/lib/ui/INDEX.md` and browse `http://localhost:5175/ds`. Compose existing `$lib/ui/primitives/*`, `$lib/ui/blocks/*`, and `$lib/ui/shells/*` instead of rebuilding components.

### 3. Keep single-use UI beside the route
Put screen-specific views inside `frontend-new/src/routes/<feature>/`. Only promote a component into `frontend-new/src/lib/ui/` when a **second surface** needs it (**Rule of Two**).

### 4. Ship all 5 mandatory states
Every user-facing screen must handle:
1. **Empty** — clear next step (never a blank void)
2. **Loading** — `Skeleton` or `StateBanner`, matching final layout height
3. **Error** — human-readable cause + direct Retry action
4. **Populated** — realistic Indonesian builder data
5. **Mobile** — `390×844` and `320px` narrow reflow with zero horizontal scroll

### 5. Follow the 3-tier responsive matrix
- **Desktop (`>= 1024px`):** `54px` Spine + `256px` Context Rail + macOS inset stage; anchored popovers, centered dialogs.
- **Tablet (`768–1023px`):** `54px` Spine + collapsible overlay Context Rail drawer (`PanelLeft`) + inset stage.
- **Mobile (`320–767px`):** Full-bleed stage, sticky `52px` topbar, safe-area `MobileTabBar` on top-level views (hidden in detail views with `<` Back), bottom sheets for `Dialog` / `Popover` / `ModelPicker` / `CommandPalette`, and `Chat | Preview` segmented switcher in Build workspace.

---

## Part 5 — Track B: Contributing to the Design System PR (`$lib/ui/` + `/ds`)

Use this track when adding or evolving a token, primitive, UI block, or shell.

### 1. Choose the right layer (strictly one-way imports)
```
tokens.css  →  primitives/  →  blocks/  →  shells/  →  routes/
```
- **Token:** `frontend-new/src/lib/ui/tokens.css` (define both Dark & Light OKLCH values and verify `>= 4.5:1` text / `>= 3:1` UI contrast).
- **Primitive:** `frontend-new/src/lib/ui/primitives/<Name>.svelte` (generic building block, zero Nomi domain logic).
- **Block:** `frontend-new/src/lib/ui/blocks/<Name>.svelte` (reusable Nomi product block used on 2+ screens).
- **Shell:** `frontend-new/src/lib/ui/shells/<Name>.svelte` (navigation or layout chrome).

Keep `$lib/ui/` **strictly presentational**: never import `$app/*`, `$lib/server/*`, or call `fetch()`. Pass data and callbacks via props.

### 2. Follow the closed-prop contract
- Use closed TypeScript union props (`variant?: 'primary' | 'secondary' | 'ghost' | 'danger'`), never open `string` or boolean look flags (`isPrimary`, `isDark`).
- Keep `class` strictly for external placement (`margin`, grid placement, width) — never to override internal colors or styling.
- Use CSS `@container` queries inside blocks/cards and `@media` at viewport shells so every component adapts cleanly inside `/ds` preview frames and real screens.

### 3. Add a live interactive specimen to `/ds`
1. Register the component entry in `frontend-new/src/routes/ds/catalog.ts`.
2. Render an interactive `<SpecimenCard responsive code={...}>` in `frontend-new/src/routes/ds/+page.svelte` (minimal text, real interactive states, working `Desktop | Tablet | Mobile` toggle, collapsed `Show code` / `Copy code`).

### 4. Sync `INDEX.md` in the same PR (CI-enforced)
Add a single scannable line (including **when NOT to use**) to `frontend-new/src/lib/ui/INDEX.md`. If you changed a global convention or layer rule, also update `.agents/skills/design-system/SKILL.md` (and `docs/design-system-v4-wiki.md`).

> **Legacy note:** Do not modify legacy `frontend-new/src/lib/ds/` tokens or components unless you also update the pixel-exact legacy component/E2E specs that depend on them. All Nomi v4 design system work lives in `frontend-new/src/lib/ui/`.

---

## Part 6 — Verification Loop & PR Submission (Zero-Surprise CI)

### 1. Run local mechanical gates (safe alongside running `npm run dev`)
```bash
cd frontend-new
npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/
npx svelte-check --tsconfig ./tsconfig.json
```
*(Tip: stop `npm run dev` before running `npm run check` or `npm run i18n` so Paraglide does not race Vite's SSR cache.)*

### 2. Run the 6-viewport visual QA check
Inspect your change at all 3 widths in both **Dark** and **Light** modes:
- Desktop `1280×800`
- Tablet `820×1180`
- Mobile `390×844` (plus `320px` narrow sanity check)

Confirm: `0` console errors, `0` horizontal overflow, keyboard `Tab` + `Escape` works cleanly, and all 5 states render properly.

### 3. Commit & push (Conventional Commits, zero AI attribution)
```bash
git add -A
git commit -m "feat(ui): add <component or flow>"
git push -u origin HEAD
```
`.githooks/commit-msg` checks your commit message locally for zero AI attribution before it even leaves your laptop.

### 4. Open your PR targeting staging and watch CI green
```bash
BASE=$(.github/scripts/pr-base.sh)
gh pr create --base "$BASE" --title "feat(ui): <short summary>" --body "..."
gh pr checks --watch
```
In your PR description:
- Attach Desktop + Mobile (Dark & Light) screenshots.
- Include `Closes KAN-XX` if linked to a Portal task card (and call `nomi_link_pr`).
- Never add AI credits, trailers, or session URLs.
- Diagnose and fix every failing check at its root cause until all checks pass.
