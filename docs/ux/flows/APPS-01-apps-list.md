# APPS-01 — Find and open my apps

- **Status:** `shipped`
- **Domain:** APPS
- **Routes:** `/(app)/projects`
- **Backend:** `projects.rs`
- **Preview:** `/redesign?view=apps`
- **Flow:** `docs/ux/flows/APPS-01-apps-list.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a builder, I want to see all my apps with their status and filter them, so that I get to the one I need fast.

## Acceptance
- Rebuilt on `$lib/ui/` inside `ChatWorkspaceShell.svelte` (matching `/redesign` `AppsListView.svelte`), with no legacy `$lib/ds/projects/` cards on the v4 surface.
- Filters: All, Live, Building, with counts (`tabular-nums`); instant search by name; sort control.
- Cards show live mascot, status badge, version, DB table count, last update, and Open / Export actions.
- No filter or search match shows a plain `StateBanner` (`empty`) with a clear-filter action.

## Happy path
1. Open Apps (`/(app)/projects`) inside `ChatWorkspaceShell.svelte`.
2. Filter by All, Live, or Building, sort, or search by app name.
3. Click a card or **Open** to launch its Build Workspace (`BUILD-01`), or click **Export** to take the code.

## States
| State | Behaviour |
|---|---|
| **Empty** | Zero apps in workspace shows `StateBanner` (`empty`) with bare Koda mascot, plain prompt ("No apps yet"), and a primary **Create new app** button opening `APPS-02`. Zero filter/search matches show "No apps match your filter" with a **Clear filters** action. |
| **Loading** | Initial list load renders matching `Skeleton` card placeholders inside the responsive grid (`zero CLS`) so filters and layout stay anchored. |
| **Error** | If loading the apps list fails, `StateBanner` (`error`) displays a plain human message ("Couldn't load your apps right now.") with a **Try again** button — zero raw HTTP status numbers or backend error codes. |
| **Populated** | Responsive grid of `ProjectCard` entries (`Live · vN` or `Building` badge, version, DB tables, last update, Export and Open workspace actions) with counts on `Segmented` filter tabs and workspace switcher in the shell. |
| **Mobile** | Inside `ChatWorkspaceShell.svelte` + slide-out drawer (no bottom tab bar): compact top bar (`[=]`, workspace pill, sort, `+`), scrollable filter pills, 1-column `ProjectCard` list with `@container (max-width: 440px)` equal-width footers, bottom-docked search input (`>=16px`), and `>=44px` touch targets at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: `AppShell` (`54px` spine + `256px` sidebar via `ChatWorkspaceShell.svelte`) with 3-column `ProjectCard` grid and inline filter/search toolbar.
- Tablet `820×1180`: collapsed overlay sidebar drawer with 2-column `ProjectCard` grid and accessible toolbar.
- Mobile `390×844` and `320px` reflow: 1-column `ProjectCard` list, adaptive full/equal-width card footers, bottom-docked search pill (`>=16px`), zero horizontal overflow.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/blocks/ProjectCard.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Rebuilt on v4 `$lib/ui/` + `/redesign` direction (`AppsListView.svelte`) inside `ChatWorkspaceShell.svelte`; only shared `Mascot.svelte`, `crew`, and `Icon.svelte` are reused from `$lib/ds/`.
- New in `$lib/ui`: none.
- Route-local: workspace filtering, sorting, and `ProjectCard` data mapping inside `/(app)/projects`.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
