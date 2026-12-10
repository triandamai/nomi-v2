# Nomi Design System v3 — Component Index

Read this index before creating or choosing any UI component. Every v3 module in `typography/` and `primitives/` must have a line here (`designSystemLint.test.ts` enforces two-way sync).

## Typography (`src/lib/ds/typography/`)

- Heading: section, page, or dialog heading with `text-balance` and tight tracking. Use Text for body prose. `src/lib/ds/typography/Heading.svelte`
- Text: body prose (`max-w-prose`) and UI copy with `text-pretty` and optional `tabular-nums`. Use Caption for secondary metadata. `src/lib/ds/typography/Text.svelte`
- Caption: secondary descriptions, timestamps, and quiet helper copy (`13px` / `12px` floor). Use Text for primary reading copy. `src/lib/ds/typography/Caption.svelte`
- Code: inline or block monospace text strictly for code, diffs, paths, and logs. Never use for timestamps or prices. `src/lib/ds/typography/Code.svelte`

## Primitives (`src/lib/ds/primitives/`)

- Card: elevated surface using 3-layer alpha shadow and concentric corner radius. Use GradientSurface when a Nomi Aura wash or active agentic conic rim is needed. `src/lib/ds/primitives/Card.svelte`
- GradientSurface: Nomi Aura OKLab/OKLCH mesh surface or active streaming conic-gradient halo (`motion-safe:`). Use Card for standard neutral surfaces. `src/lib/ds/primitives/GradientSurface.svelte`
- Badge: compact sentence-case status or category pill (`12px` floor, icon or dot + label, never color alone). Use Button for clickable actions. `src/lib/ds/primitives/Badge.svelte`
- Divider: subtle translucent separator for rare cases where `>= 2×` proximity spacing is not enough. Prefer spacing first. `src/lib/ds/primitives/Divider.svelte`
- Skeleton: calm OKLab shimmer placeholder matching final content geometry (`motion-reduce` static). `src/lib/ds/primitives/Skeleton.svelte`

## Core Modules (`src/lib/ds/`)

- Button: runs an action or navigates via `href`. Use IconButton for icon-only actions. `src/lib/ds/actions/Button.svelte`
- IconButton: icon-only button requiring an action `aria-label`. Use Button when a visible label fits. `src/lib/ds/actions/IconButton.svelte`
- TextField: single-line form field with label, helper, and inline error. Use Composer for multi-line prompt input. `src/lib/ds/inputs/TextField.svelte`
- Composer: multi-line prompt composer primitive. Use TextField for single-line form fields. `src/lib/ds/inputs/Composer.svelte`
- Icon: Lucide icon wrapper (`1.5px` stroke, `aria-hidden` by default). `src/lib/ds/foundations/Icon.svelte`
- Mascot: Nomi crew agent mascot shapes at `16` / `20` / `32` / `96`. `src/lib/ds/agents/Mascot.svelte`
- Dialog: modal dialog over scrim (`focus-visible`, `Escape` handling, `aria-labelledby`). `src/lib/ds/overlays/Dialog.svelte`
- Tooltip: hover/focus tooltip. `src/lib/ds/overlays/Tooltip.svelte`
- Toast: non-blocking live-region status notice. `src/lib/ds/overlays/Toast.svelte`
- AppShell: thread-first desktop & mobile shell with collapsible sidebar and optional right rail. `src/lib/ds/shells/AppShell.svelte`
- Sidebar: quiet tonal navigation rail with zero dead zones between stacked rows. `src/lib/ds/chrome/Sidebar.svelte`
- TopBar: minimal calm page header with natural-language context. `src/lib/ds/chrome/TopBar.svelte`
- ChatComposer: floating builder composer with Nomi Aura active streaming rim and calm model/cost pill. `src/lib/ds/thread/ChatComposer.svelte`
- ProjectCard: modern layered-shadow project card with concentric tiles and plain status pill. `src/lib/ds/projects/ProjectCard.svelte`
