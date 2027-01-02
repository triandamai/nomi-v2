# HOME-06 — Start from a template or remix a community app

- **Status:** `building`
- **Domain:** HOME
- **Routes:** `/(app)`, `/(app)/projects/[id]`
- **Backend:** `GET /api/showcase`, `PUT /api/projects/:id/showcase`, `POST /api/showcase/:id/remix`, `POST /api/projects`
- **Preview:** `/flows?story=HOME-06`
- **Flow:** `docs/ux/flows/HOME-06-explore-and-remix.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a business owner on Home who is unsure how to describe an app from scratch, I want to look at pictures of finished apps and start from one, so that I land in an editable app instead of an empty box.

## Acceptance
- A panel under the message box, visible from the first screen on desktop, has Search, the tabs Nomi templates and Community, and Browse all.
- Nomi templates are always there, so the panel is never empty: 6 templates with a 16:9 picture each, 4 at first and the rest with Browse all.
- A template opens its picture and the message it starts with; Start from this puts that message in the box in App mode with the cursor in it. Nothing is built before the person sends it.
- Community lists the apps whose owners turned Showcase on, on any host (Shipyard, Cloud Run, Cloudflare, Fly), with the first picture they uploaded. No picture shows the one-line description in a drawn window.
- An app its owner marked Remixable is copied with `POST /api/showcase/:id/remix` and opens in its workspace. Any other app opens its live address in a new tab.
- Search looks at the name, kind, description and team, in the open tab, and ignores the limit of 4.

## Happy path
1. The builder opens Home and sees the top of the panel under the starter chips.
2. They click a template, read its message and press Start from this.
3. They change the message and send it, and Koda builds it (BUILD-01).
4. Or they open Community and press an app to remix it, or visit it.

## States
| State | Behaviour |
|---|---|
| **Empty** | Community with no apps says how to be shown there. A search with no match names the words and suggests describing the app instead. |
| **Loading** | Templates need no loading. Community shows 4 card placeholders while the list streams in. |
| **Error** | If the list fails, Community offers Try again and the templates still work. If a remix fails, a banner says so and the draft stays. |
| **Populated** | Two columns of large cards: picture, name, who made it, and the kind (templates) or Remix or Visit (community). |
| **Mobile** | Search, tabs and Browse all are full-width 44px rows, cards are one column, and the preview is a bottom sheet. |

## Viewports
- Desktop 1280×800: panel up to 1200px wide, 2 columns.
- Tablet 820×1180: 2 columns, clear of the Recent drawer.
- Mobile 390×844 and 320 reflow: 1 column.

## Components
- `src/lib/ui/blocks/CommunityCard.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Skeleton.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none. `CommunityCard` gained `href`, for an app that is visited and not copied.
- Route-local: `HomeShowcase.svelte` and `ExamplePeek.svelte` beside `HomeMain.svelte`. Templates and their pictures are in `$lib/home/templates`.

## Notes
- The template pictures are Nomi's own illustrations, not apps Koda built, so the preview never says Koda made them.

## Verification
- [x] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [x] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
