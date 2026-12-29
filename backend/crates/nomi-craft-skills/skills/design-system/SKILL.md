---
name: design-system
audience: both
delivery: always
description: "Shared Nomi component standard on bits-ui, shadcn-svelte and cnblocks patterns for internal tools and landing pages."
license: MIT
source: Nomi (aligned with huntabyte/bits-ui, huntabyte/shadcn-svelte, SikandarJODD/cnblocks, MIT)
---

# Design System Standard (`bits-ui` + `shadcn-svelte` + `cnblocks`)

Build internal tools and landing pages on one predictable stack: `bits-ui` for accessible behavior, `shadcn-svelte` (`#lib/components/ui/*`) for styled primitives, and `cnblocks`-style section blocks composed from them.

## 1. Shared semantic token contract (`src/routes/layout.css`)
Lock the project's brand palette in `DESIGN-SYSTEM.md` (Stage 1), then map every color onto these exact semantic tokens in `:root` / `@theme inline`:
- Grounds & text: `--background`, `--foreground`, `--card`, `--card-foreground`, `--popover`, `--popover-foreground`
- Actions & emphasis: `--primary`, `--primary-foreground`, `--secondary`, `--secondary-foreground`, `--muted`, `--muted-foreground`, `--accent`, `--accent-foreground`, `--destructive`
- Structure & focus: `--border`, `--input`, `--ring`, `--radius`

Sora's designs and Koda's code reference these exact semantic roles so handoffs and follow-up edits never drift.

## 2. Component selection cutoffs (reuse before writing new markup)
Check the starter's pre-installed `#lib/components/ui/*` kit first (`avatar`, `badge`, `bars`, `button`, `card`, `checkbox`, `dialog`, `dropdown-menu`, `input`, `label`, `picture`, `select`, `separator`, `sheet`, `sonner`, `switch`, `table`, `tabs`, `textarea`):
- Action vs choice vs menu: `Button` for actions, `Select` for picking 1 value from a fixed list, `DropdownMenu` for contextual actions, `Tabs` for switching peer views in place.
- Overlays: `Dialog` for centered confirmation or focused forms, `Sheet` for side/bottom drawers (mobile carts, filters, detail inspectors), `Sonner` for non-blocking feedback and Undo toasts.
- Missing interactive primitives: import directly from `bits-ui` (`Accordion`, `Popover`, `Tooltip`) instead of hand-rolling `<div onclick>` widgets.
- Charts & media: use starter `Bars` (or clean SVG) for metrics and `Picture` for framed images.

## 3. Standard block patterns (adapted from `cnblocks`, filtered by visual restraint)
Compose pages from proven section blocks while stripping pill eyebrows, `01/02` prefixes, decorative glows, and generic 3-column icon-in-circle trios:
- Internal tools, dashboards & POS:
  - Workspace Shell: collapsible sidebar on desktop + labeled bottom bar on `390px` phone (one shell in `+layout.svelte`).
  - KPI + Evidence: one compact metric row paired directly with its chart (`Bars`) or ranked breakdown—never duplicate the same KPI numbers twice.
  - Filterable Table / List: search + `Select`/`Tabs` filters above `Table` on desktop and compact stacked cards on `390px` (never render both at once).
  - Split Operator View (POS / Inbox / Schedule): main grid/list beside a sticky `h-[calc(100dvh-4rem)]` order/detail panel whose inner list scrolls while totals and the single primary action stay pinned.
  - Settings & Forms: grouped two-column form sections with `Input`, `Textarea`, `Switch`, `Checkbox`, `Select`, and `Separator`.
- Landing pages & public sites:
  - Hero Block: editorial split (copy + dominant visual/interactive product fragment) or full-bleed photo with scrim; 1 primary CTA + optional quiet secondary CTA.
  - Bento / Feature Block: asymmetric 2-4 tile grid showing real product subjects, live controls, or photography.
  - Pricing Block: 2-3 clear tiers with billing toggle (`Switch`/`Tabs`), 1 highlighted recommended plan (`Card`), real terms beside prices.
  - Proof & Stats Block: concrete quotes or verified metrics in calm rows.
  - FAQ Block: `bits-ui` `Accordion` with plain answers.
  - Closing CTA + Compact Footer: focused action band and tidy multi-column footer.

## 4. Layer boundaries (multi-screen apps)
- One-way imports: routes (`src/routes/**`) -> feature composites (`src/lib/components/*.svelte`) -> UI primitives (`src/lib/components/ui/**`). Primitives never import composites.
- Promote a repeated UI block into `src/lib/components/` once a second screen uses it.
- Model primitive variants as closed TypeScript unions (`variant`, `size`), using `class` only for outer placement (`w-full`, `mt-4`, `shrink-0`).
