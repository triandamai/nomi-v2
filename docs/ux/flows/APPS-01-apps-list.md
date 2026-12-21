# APPS-01 — Find and open my apps

- **Status:** `designed`
- **Domain:** APPS
- **Routes:** `/(app)/projects`
- **Backend:** `projects.rs`
- **Preview:** `/redesign?view=apps`
- **Flow:** `docs/ux/flows/APPS-01-apps-list.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to see all my apps with their status and filter them, so that I get to the one I need fast.

## Acceptance
- Filters: All, Live, Building, with counts; search by name.
- Cards show status, version, tables and last update; Open and Export on each.
- No match shows "No apps match …" with a clear-filter action.

## Happy path
1. Open Apps.
2. Filter or search.
3. Open workspace (BUILD-01) or Export.

## States
| State | Behaviour |
|---|---|
| **Empty** | Workspace with zero apps shows a calm starter card with **Create new app** and **Import from GitHub**; zero search/filter matches show `"No apps match …"` with **Clear filters**. |
| **Loading** | Skeleton 3-column `ProjectCard` grid while workspace projects and live deploy badges load. |
| **Error** | Plain-language `StateBanner` with Retry if loading the project list fails. |
| **Populated** | Warung Kopi Menu (Live · v3), Laundry Bu Ani Tracker (building), Deck Promo Kopi Susu (Live · v2). |
| **Mobile** | 100% `$lib/ui/` mobile Apps screen inside `ChatWorkspaceShell` + `MobileDrawer`: floating `[=]` · centered `[● Workspace ▾]` pill · `[⇅]` `[+]` topbar, filter tabs, single-column v4 app cards, bottom-docked search pill, v4 detail view with `Ask Koda` bar, and v4 `Dialog` sheets (New app, Sort, Workspace, Rename, Stop, Publish, typed-name Delete, Move). |

## Viewports
- Desktop 1280×800: 3-column grid.
- Tablet 820×1180: 2 columns.
- Mobile 390×844 and 320 reflow: 1-column v4 app cards with floating topbar, bottom-docked search pill, and slide-out `MobileDrawer` (no bottom tab bar).

## Components
- `src/lib/ui/blocks/ProjectCard.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/projects` cards.
- New in `$lib/ui`: none.
- Route-local: none.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
