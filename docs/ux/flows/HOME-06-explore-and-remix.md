# HOME-06 — Preview an example or remix a community app

- **Status:** `proposed`
- **Domain:** HOME
- **Routes:** `/(app)`, `/(app)/projects/[id]`
- **Backend:** `GET /api/showcase`, `POST /api/showcase/:id/remix`, `POST /api/projects`
- **Preview:** `/flows?story=HOME-06`
- **Flow:** `docs/ux/flows/HOME-06-explore-and-remix.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a first-time or returning Indonesian business owner on Home who is unsure how to phrase an app prompt from scratch, I want to preview curated starter examples or remix a live community app in one tap, so that I land directly in an editable Build Workspace with real screens, data, and a tailored prompt ready for Koda and Sora.

## Acceptance
- Clicking a starter chip on Home opens a preview dialog showing a real 16:9 screenshot, what the example includes, and a primary `Use this prompt` action that pre-fills the Home composer in Web mode and focuses the prompt field.
- Scrolling below the composer reveals the Community Showcase grid with stack category filter tabs (`All` plus each stack with counts, keyboard-navigable via APG `tablist` arrow keys) and 16:9 `CommunityCard` items without gradient overlays.
- Clicking a community card triggers `POST /api/showcase/:id/remix` with a visible busy state on that card and navigates directly into the cloned project's Build Workspace (`/(app)/projects/[id]`) where Koda and the live preview are ready to customize.
- While Home's streamed showcase payload is still arriving, calm `Skeleton` card placeholders reserve space without layout shift; if the showcase fetch or a remix request fails, an inline `StateBanner` quotes what happened in plain language and offers `Try again` or `Dismiss`.

## Happy path
1. The builder lands on `/(app)` (`/`) and sees starter chips beneath `PromptComposer` (`Kasir warung kopi`, `Katalog toko batik`, `Booking barbershop`) and the Community Showcase grid below the fold.
2. Tapping a starter chip opens `ExamplePeek` (`Dialog`), letting the builder inspect the example layout before clicking `Use this prompt` to load and customize the brief in `PromptComposer`, or dismissing back to Home.
3. Alternatively, the builder filters the Community Showcase by category pill and clicks a `CommunityCard` (`Remix`), cloning the template via `POST /api/showcase/:id/remix` and opening `/(app)/projects/[id]` with the forked files ready to edit and publish.

## States
| State | Behaviour |
|---|---|
| **Empty** | When no community showcase items exist yet, the showcase section stays hidden so Home remains a calm single-focal composer; when a category filter matches zero cards, an inline `StateBanner` (`kind="empty"`) offers `Show all` to reset the filter. |
| **Loading** | While `data.ready` streams the initial showcase list, 3 `Skeleton` (`shape="card"`) placeholders with `role="status"` and `aria-busy="true"` hold the grid rhythm; clicking a card sets `busy` on that `CommunityCard` while the remix project is provisioned. |
| **Error** | If `GET /api/showcase` fails, `StateBanner` (`kind="error"`) explains that community apps could not load and offers `Try again`; if `POST /api/showcase/:id/remix` fails, an actionable `StateBanner` explains why and lets the builder dismiss or retry without losing their composer draft. |
| **Populated** | Up to 6 Indonesian builder apps (`Warung Kopi Senja`, `Kasir UMKM`, `Studio Foto Bandung`) render with crisp 16:9 screenshots (`--nv-img-outline`), maker attribution, stack pills, and single-click remix into Build Workspace. |
| **Mobile** | On `390×844` (and `320px` reflow), starter chips scroll horizontally without clipping, category filter tabs wrap or scroll cleanly with `>= 44px` touch height, `ExamplePeek` opens as a mobile bottom sheet, and `CommunityCard` stacks in a single full-width column. |

## Viewports
- Desktop 1280×800: 3-column `CommunityCard` grid (`minmax(240px, 1fr)`), centered `ExamplePeek` modal dialog, and inline category `tablist` beside the section heading.
- Tablet 820×1180: 2-column `CommunityCard` grid with collapsible rail drawer and full keyboard `tablist` navigation.
- Mobile 390×844 and 320 reflow: 1-column `CommunityCard` stack, horizontal swipeable `StarterChips`, bottom-sheet `ExamplePeek`, and `>= 44px` touch targets.

## Components
- `src/lib/ui/blocks/StarterChips.svelte`
- `src/lib/ui/blocks/CommunityCard.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`

## Design system decisions
- Ported from `$lib/ds`: none — builds entirely on Nomi DS v4 primitives and blocks.
- New in `$lib/ui`: none — reuses `StarterChips`, `CommunityCard`, `Dialog`, `Skeleton`, and `StateBanner`.
- Route-local: `ExamplePeek.svelte` beside `src/routes/(app)/HomeMain.svelte` (used only by Home).

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
