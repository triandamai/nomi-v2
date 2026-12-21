# BUILD-08 — See who is here and where they are looking

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_presence.rs`, `realtime.rs`, `project_members.rs`
- **Preview:** `/projects/p1`
- **Flow:** `docs/ux/flows/BUILD-08-presence-and-cursors.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a team building together, I want to see teammates' avatars and live, name-tagged cursors on the preview and canvas, and follow one of them, so that we work like in Figma.

## Acceptance
- Avatars of people in the app show at the top; more than four collapse into "+N".
- Each teammate's cursor carries their name and colour and disappears when they leave.
- "Follow" keeps my view on a teammate until I move.

## Happy path
1. Open a shared workspace project `/(app)/projects/[id]` (`GET|POST /api/projects/:id/presence` + WebSocket `/api/projects/:id/ws`); active teammates appear as color-coded avatar pills in the preview bar.
2. Watch teammates' live name-tagged cursors move across the preview/code tab as **Koda** streams updates to everyone in real time.
3. Click a teammate's avatar to **Follow** their active tab, route, and scroll position until you scroll or click away (`Escape` or manual pan exits Follow cleanly).

## States
| State | Behaviour |
|---|---|
| **Empty** | Solo builder sees only the **Invite** button in the top bar without redundant single-user cursor clutter. |
| **Loading** | Presence socket connects silently in the background without blocking chat or preview rendering. |
| **Error** | If the realtime socket drops, stale teammate cursors fade out automatically after timeout and a subtle reconnecting indicator recovers on reconnect. |
| **Populated** | Up to 4 teammate avatar circles (`+N` overflow popover for larger teams), colored cursor tags (`Siti Rahma`), and an active `Following Siti · Stop` banner while following. |
| **Mobile** | Compact avatar stack in the 390px workspace header; tapping opens a bottom-sheet collaborator list with one-tap **Follow** and **Invite** actions. |

## Viewports
- Desktop 1280×800: inline collaborator avatar stack in `PreviewBar` + live canvas/preview cursors + Follow bar.
- Tablet 820×1180: compact avatar stack (`max 3 + overflow`) in `PreviewBar`.
- Mobile 390×844 and 320 reflow: compact presence pill opening collaborator bottom sheet.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: peer color tokens (`--nm-peer-1`, `--nm-peer-2`) paired with `$lib/ui` `PreviewBar` and `Popover`.
- New in `$lib/ui`: none.
- Route-local: presence overlay inside `src/routes/(app)/projects/[id]/WorkspacePage.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
