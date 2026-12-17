---
name: design-system
description: How Nomi's Design System (v4 $lib/ui and legacy v3 $lib/ds) is structured, its conventions, responsive contracts, and rules. Use when building or changing any UI in frontend-new or desk.
---

# Nomi Design System (v4 + v3 Compatibility)

## Structure & Source of Truth

- **New Nomi v4 Design System (`frontend-new/src/lib/ui/`):** Single source of truth for the redesigned product (`/redesign`) and the Interfere-style visual portal (`/ds`).
  - Ordered one-way layers: `tokens.css` → `primitives/` → `blocks/` → `shells/` → routes. `INDEX.md` lists every component.
  - Imports go strictly one way (`primitives` never import `blocks` or `shells`; `blocks` never import `shells`).
  - Two-way component index: `frontend-new/src/lib/ui/INDEX.md` (lint-enforced by `src/lib/ui/lint/uiSystemLint.test.ts`).
  - Visual showcase portal: `http://localhost:5175/ds` (`frontend-new/src/routes/ds/`).
- **Legacy v3 / shared foundations (`frontend-new/src/lib/ds/`):** Hosts shared `Mascot.svelte` (`16 | 20 | 32 | 96`) and `Icon.svelte` (`12 | 13 | 14 | 15 | 16 | 18 | 20 | 22 | 26`), plus legacy surfaces and `desk/` compatibility (`src/lib/ds/lint/`).

## User Stories, `.pen` Flows & Promotion

- **Every page has a story + paired `.pen` file:** `docs/ux/INDEX.md` lists them; each lives in `docs/ux/flows/<ID>-<slug>.md` paired with `docs/ux/flows/<ID>-<slug>.pen` (screens, states, and connected flow arrows rendered & edited at `/flows`). Add one with `node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>` (scaffolds both `.md` and `.pen`).
- **Keep `.pen` synced with the final UI:** Whenever you design or update a user story, update its `.pen` frames and `flow.edges` arrows in the same PR and verify visually in `/flows` (also read `.claude/skills/nomi-ui-flows/SKILL.md`).
- **Status follows production:** `proposed` → `designed` (in `/flows` + `/ds`, states may still say "Not designed yet") → `building` (all 5 states designed, PR number set) → `shipped` (route imports `$lib/ui`, not `$lib/ds`, e2e exists, every box ticked).
- **Rule 0 — port before you create:** before adding a component to `$lib/ui`, look for its twin in `$lib/ds` (chat alone has ~80 parts: `Citation`, `Sources`, `Diff`, `CodeBlock`, `DataTable`, `Reminder`, `ApprovalCard`, `Handoff`, `ErrorCallout`…). Port it with v4 tokens and v4 props; record the mapping under "Design system decisions" in the story.
- **Where a component goes:** route-local by default → `primitives/` (no Nomi knowledge, 2+ stories) → `blocks/` (Nomi composite, presentational, 2+ stories) → `shells/` (app-wide frame, rare). Promoting means: cite the stories, add the `INDEX.md` line with "use X instead when…", add a `/ds` specimen with every state.
- **Twins stay frozen:** components the old `frontend/` app copies keep their props in `$lib/ds` until that app is retired (`npm run test:twins`).

## Responsive Contracts (Desktop · Tablet · Mobile)

- **Desktop (`>= 1024px`):** `54px` edge-to-edge Spine + `256px` Context Rail + macOS inset rounded stage (`14px` radius, `8px` inset, `--nv-panel-shadow`). Popovers anchor to triggers; dialogs center.
- **Tablet (`768px – 1023px`):** `54px` Spine + collapsible overlay Context Rail drawer (`PanelLeft`) + macOS inset stage.
- **Mobile (`320px – 767px`):** Full-bleed edge-to-edge stage (`0px` inset), sticky `52px` topbars, safe-area `MobileTabBar` on top-level views (hidden inside detail Chat/Build views with `<` Back), bottom sheets for `Dialog`, `Popover`, `ModelPicker`, and `CommandPalette`, and `Chat | Preview` segmented workspace switcher.

## Conventions & Rules (Not X, Use Y)

- **Not raw hex or arbitrary values (`#10b981`, `w-[200px]`):** Use `--nv-*` OKLCH semantic tokens from `$lib/ui/tokens.css` (`--nv-bg`, `--nv-rail`, `--nv-surface`, `--nv-accent`, `--nv-warn-badge-bg`, `--nv-aura-1..5`).
- **Not boxed Nomi mascots:** Render `Mascot` bare (`16 / 20 / 32 / 96`) — never wrap the mascot in an avatar circle or square box.
- **Not black primary CTAs:** Use Nomi emerald (`--nv-accent` / `Button variant="primary"`) for primary actions (`+`, `Ask Nomi ↑`, `Publish`).
- **Not gradient overlays on community cards:** Use real 16:9 thumbnails with `outline: 1px solid var(--nv-img-outline); outline-offset: -1px`.
- **Not orb spinners for thinking:** Use `ThinkingTimeline` with borderless text-shimmer animation (`prefers-reduced-motion` guarded) and aligned `18px` vertical rail.
- **Not open `string` or boolean look props on primitives:** Use closed TypeScript unions (`variant?: 'primary' | 'secondary' | 'ghost' | 'danger'`).
- **Not styling via `class` on primitives:** `class` sets external layout/placement only; add a prop or variant in the primitive file instead.
- **Not `outline: none` without `:focus-visible`:** Rely on the verified `2px solid var(--nv-accent)` `:focus-visible` ring in `tokens.css`.
- **Not `< 16px` mobile inputs or `< 24px` touch targets:** Keep mobile `<input>`, `<textarea>`, `<select>` at `>= 16px` and mobile touch targets at `40–48px` (pseudo-element hit expansion for compact checkboxes/switches).
- **Not `type="number"` for OTP/codes or paste blocking:** Use `OtpInput` (`type="text" inputmode="numeric"`).
- **Not disabled submit buttons waiting on form validity:** Validate on submit with `aria-invalid` and `aria-describedby`.
- **Not conditional live regions (`{#if msg}<div role="status">`):** Mount `Toast` once so the `role="status"` container exists before updates arrive.
- **Not raw HTTP status or backend error codes in user-facing UI (`429 · too_many_codes`, `410 · expired`, `500`, `google · …`):** Show plain human cause + next action in `StateBanner` or field error; keep internal error codes in server logs only.
- **Not `transition: all` or `h-screen`:** List exact transitioned properties and use `100dvh`.
- **Not comments in component code:** Keep code self-explanatory via names, types, and structure.
- **Exceptions:** `tokens.css` (OKLCH definitions), `src/lib/ds/agents/shapes.ts` (mascot SVG paths).

## Craft

- Judgment calls and v4 values for motion, multi-step flows, sheets, gates, forms, type, color and surfaces live in `nomi-interface-craft` (`.claude/skills/nomi-interface-craft/SKILL.md`). Read it before building a screen, form, transition or flow.

## Verification

1. Run unit, design system and user-story lint: `cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/`
2. Run type check (safe alongside live dev server): `cd frontend-new && npx svelte-check --tsconfig ./tsconfig.json`
3. Inspect `/ds` and `/redesign` visually at `1280×800` (Desktop), `820×1180` (Tablet), and `390×844` / `320×568` (Mobile) in Dark & Light modes.
