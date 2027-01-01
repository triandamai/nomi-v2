---
name: design-system
audience: both
delivery: always
description: "Shared Nomi component standard on bits-ui, shadcn-svelte and cnblocks patterns for internal tools and landing pages."
license: MIT
source: Nomi (aligned with huntabyte/bits-ui, huntabyte/shadcn-svelte, SikandarJODD/cnblocks, MIT)
---

# Design System Standard (`bits-ui` + `shadcn-svelte` + `cnblocks`)

Build on one stack: `bits-ui` behavior, `shadcn-svelte` (`#lib/components/ui/*`) primitives, and `cnblocks`-style blocks.

## 1. Shared semantic tokens (`src/routes/layout.css`)
Lock the brand palette in `DESIGN-SYSTEM.md` (Stage 1), then map every color onto `:root` / `@theme inline`:
- Grounds & text: `--background`, `--foreground`, `--card`, `--card-foreground`, `--popover`, `--popover-foreground`
- Actions & emphasis: `--primary`, `--primary-foreground`, `--secondary`, `--secondary-foreground`, `--muted`, `--muted-foreground`, `--accent`, `--accent-foreground`, `--destructive`
- Structure & focus: `--border`, `--input`, `--ring`, `--radius`

## 2. Component cutoffs (reuse before writing new markup)
Check starter `#lib/components/ui/*` first (`avatar`, `badge`, `bars`, `button`, `card`, `checkbox`, `dialog`, `dropdown-menu`, `input`, `label`, `picture`, `select`, `separator`, `sheet`, `sonner`, `switch`, `table`, `tabs`, `textarea`):
- Actions/choices: `Button` (actions), `Select` (pick 1 from fixed list), `DropdownMenu` (contextual actions), `Tabs` (switch peer views).
- Overlays: `Dialog` (confirmations/forms), `Sheet` (side/bottom drawers), `Sonner` (non-blocking/Undo toasts).
- Missing primitives: import from `bits-ui` (`Accordion`, `Popover`, `Tooltip`) instead of hand-rolling `<div onclick>`.
- Charts & media: use starter `Bars` (or clean SVG) and `Picture`.

## 3. Standard block patterns (adapted from `cnblocks`)
- Internal tools, dashboards & POS:
  - Workspace Shell: collapsible desktop sidebar + labeled `390px` bottom bar in `+layout.svelte`.
  - KPI + Evidence: one compact metric row paired with its chart (`Bars`) or ranked breakdown.
  - Filterable Table/List: search + `Select`/`Tabs` above desktop `Table` and stacked `390px` cards (never render both at once).
  - Split Operator View (POS/Inbox/Schedule): main grid beside sticky `h-[calc(100dvh-4rem)]` detail/order panel with inner list scroll and pinned totals + primary action.
  - Settings & Forms: grouped two-column form sections with `Input`, `Textarea`, `Switch`, `Checkbox`, `Select`, `Separator`.
- Landing pages & public sites:
  - Hero: editorial split or full-bleed photo with scrim; 1 primary CTA + optional quiet secondary CTA.
  - Bento/Feature: asymmetric 2-4 tile grid with real subjects, live controls, or photos.
  - Pricing: 2-3 tiers with billing toggle (`Switch`/`Tabs`), 1 highlighted `Card`, real terms beside prices.
  - Proof & Stats: concrete quotes or verified metrics in calm rows.
  - FAQ: `bits-ui` `Accordion` with plain answers.
  - Closing CTA + compact multi-column footer.

## 4. Layer boundaries (multi-screen apps)
- One-way imports: `src/routes/**` -> `src/lib/components/*.svelte` -> `src/lib/components/ui/**`.
- Promote repeated blocks into `src/lib/components/` on second use; model primitive variants as closed TypeScript unions, using `class` only for outer placement.
