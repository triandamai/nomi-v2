# Nomi Design System v4 — Wiki & Source Brain

Canonical reference for Nomi's evolved agent-first Design System (`frontend-new/src/lib/ui/`), its Interfere-style visual portal (`/ds`), and the redesigned full-flow product experience (`/redesign`).

## Live Portals (Local Dev)

- **Design System Portal (Visual UI Blocks):** `http://localhost:5175/ds`
- **Screenshot-Captured Flow Book (`/flows`):** `http://localhost:5175/flows` — every user story pairs its markdown spec with a `.flow.json` manifest and real Dark & Light WebP screenshots captured from live `$lib/ui/` routes via `npm run flows:snap` (zero `.pen` files under `docs/ux/flows/`).
- **Full Redesigned App (Desktop · Tablet · Mobile):** `http://localhost:5175/redesign`
  - Direct views: `?view=home`, `?view=crew`, `?view=chat`, `?view=build`, `?view=apps`, `?view=inbox`, `?view=settings`, `?view=auth`, `?view=onboarding`, plus `&theme=light|dark` and `&pane=chat|preview`.

## Single Source of Truth

| Layer | Path | Count | Enforced By |
|---|---|---|---|
| **Tokens** | `frontend-new/src/lib/ui/tokens.css` | 5 groups (OKLCH Dark/Light/System, Aura, Radius, Shadow, Motion) | `uiSystemLint.test.ts` (no raw hex) |
| **Primitives** | `frontend-new/src/lib/ui/primitives/` | 14 | `INDEX.md` two-way sync + closed unions + one-way imports |
| **UI Blocks** | `frontend-new/src/lib/ui/blocks/` | 21 | `INDEX.md` two-way sync + one-way imports + a11y lint |
| **Shells** | `frontend-new/src/lib/ui/shells/` | 4 | `INDEX.md` two-way sync + Desktop/Tablet/Mobile contracts |
| **Shared Foundations** | `frontend-new/src/lib/ds/agents/Mascot.svelte`, `foundations/Icon.svelte` | 2 | Closed size unions (`16/20/32/96`, `12..26`) |
| **Agent Index** | `frontend-new/src/lib/ui/INDEX.md` | 39 entries | `uiSystemLint.test.ts` |
| **Agent Skill** | `.claude/skills/design-system/SKILL.md` | Rules & exceptions | Read before any UI change |

## Visual Language

1. **Obsidian & Alabaster OKLCH surfaces** — Calm dark (`oklch(0.142 0.006 260)`) and warm architectural light (`oklch(0.985 0.002 95)`), never `#000` glare.
2. **Nomi Emerald primary accent** — Primary actions (`+`, `Ask Nomi ↑`, `Publish`) use `--nv-accent`; crisp amber/orange (`--nv-warn-badge-bg`) marks `Needs you` with verified contrast in both Light and Dark modes.
3. **Figma Nomi Aura (`in oklab` / `in oklch`)** — Soft velvety 5-stop pastel aura (`Sky`, `Aqua`, `Orchid`, `Mint`, `Honey`) used for ambient hero/auth washes and active streaming composer rims (`prefers-reduced-motion` guarded).
4. **Bare Animated Crew Mascots** — `Nomi`, `Koda`, `Dana`, `Sora`, `Kala`, and `Rena` always render bare (never boxed inside avatar squares or circles).
5. **macOS Inset Desktop Panel** — `54px` edge-to-edge Spine + `256px` Context Rail + `14px` rounded inset stage (`8px` inset, `--nv-panel-shadow`), aligned `52px` topbars, transparent Home header that never cuts content on scroll.
6. **Zero-Orb Thinking Process** — Borderless text-shimmer `Thinking…` trigger with aligned `18px` vertical timeline rail, inline diffs (`+42 -6`), reasoning notes, verification chips, and emerald `Finished` check.

## Responsive Matrix (Desktop · Tablet · Mobile)

| Flow | Desktop (`>= 1024px`) | Tablet (`768–1023px`) | Mobile (`320–767px`) |
|---|---|---|---|
| **Navigation Shell** | `54px` Spine + `256px` Rail + macOS inset stage | `54px` Spine + slide-over Rail drawer + inset stage | Full-bleed stage + safe-area `MobileTabBar` (`5` tabs); hidden in detail Chat/Build with `<` Back |
| **Home Composer** | 1-row footer (`+ Attach`, `App/Deck/Chat`, `ModelPicker`, Mic, `Ask Nomi ↑`), 3-col Community cards | Adaptive 2-col Community grid | Balanced 2-row footer (`+ App/Deck/Chat` on row 1; `ModelPicker` ↔ `Mic` + green `↑` on row 2), swipe starter chips, 1-col Community |
| **Crew Messenger & Chat** | Persistent left `256px` Crew list beside active Chat | Slide-over Crew drawer + full Chat | Full-screen Crew Inbox tab → pushes full-screen Crew Chat with `<` Back |
| **App Build Workspace** | Drag-resizable Build Chat (`270–620px`) + Preview/Code/Ops stage | Compact split or rail toggle | `< Apps` + Tools Bottom Sheet + green `Publish` header + `Chat \| Preview` segmented switcher + Console dot |
| **ModelPicker / Dialogs / Search** | Trigger-anchored popover / centered modal | Edge-clamped popover / centered modal | Native bottom sheet (`20px` top radius, grabber pill, scrim) |
| **Full Settings (10 sections)** | Left `204px` sub-rail + cards | Left sub-rail or scrollable pills | Horizontal scrollable section pills + stacked accessible rows |
| **Auth & Onboarding** | Centered Aura-washed card (`380px` / `520px`) | Centered card | Full-width card, `>= 16px` inputs, paste-safe `OtpInput` |

## Complete Component Inventory (39 Modules)

### Primitives (`src/lib/ui/primitives/` — 14)
`Button` · `Input` · `Textarea` · `Select` · `Switch` · `Checkbox` · `RadioGroup` · `Segmented` · `Badge` · `Card` · `Dialog` · `Popover` · `Toast` · `Skeleton`

### UI Blocks (`src/lib/ui/blocks/` — 21)
- **Auth & Onboarding:** `AuthCard` · `OtpInput` · `OnboardingFlow`
- **Home & Prompting:** `PromptComposer` · `StarterChips` · `CommunityCard`
- **Crew & Chat:** `CrewRow` · `ThinkingTimeline` · `ModelPicker` · `MessageArtifactCard` · `ChatTurn`
- **Build Workspace & Ops:** `PreviewBar` · `MilestoneCard` · `BuildConsole` · `OpsPanel` · `ProjectCard`
- **Full Settings & Billing:** `SettingsShell` · `SettingRow` · `PlanCard`
- **Inbox & Honest States:** `InboxRow` · `StateBanner`

### Shells (`src/lib/ui/shells/` — 4)
`AppShell` · `MobileTabBar` · `TopBar` · `CommandPalette`

## Accessibility & Lint Gates

- Run `cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/`
- Run `cd frontend-new && npx svelte-check --tsconfig ./tsconfig.json`
- Run `cd frontend-new && npm run build && npm run flows:snap` after UI route changes to keep `/flows` screenshots synced (`uxFlowLint.test.ts` forbids `.pen` files under `docs/ux/flows/` and checks every capture image exists on disk).
- Every PR must pass `.github/workflows/no-ai-attribution.yml`, zero comments in code, `320px` WCAG 1.4.10 reflow, `:focus-visible` `>= 3:1` rings, `44px` mobile hit targets, and `>= 16px` mobile inputs.
