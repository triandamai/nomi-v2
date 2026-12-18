# BUILD-08 — See who is here and where they are looking

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_presence.rs`, `realtime.rs`, `project_members.rs`
- **Preview:** none yet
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
1. Open a shared project in `/(app)/projects/[id]` while teammates are active; up to four avatars appear in `PreviewBar`, with additional teammates collapsed into a `+N` pill (`tabular-nums`).
2. Activate the avatar stack (`Popover` on desktop, `Dialog` bottom sheet on mobile) to inspect each teammate's current view/file (`Preview`, `Design`, `Code`, or `Console`) and click **Follow**.
3. On the same view (preview, design canvas, or code), each teammate's live name-tagged cursor moves smoothly in their assigned peer tint and clears automatically when they close the tab or time out.
4. While following a teammate, a quiet status pill ("Following Sari" + **Stop following**) stays pinned; view switches, preview scroll/navigation, canvas camera pan/zoom, and active code line mirror them until the user manually moves, clicks another file, or clicks **Stop following**.

## States
| State | Behaviour |
|---|---|
| **Empty** | When no teammates have the project open, the presence stack renders nothing so `PreviewBar` stays uncluttered (zero empty avatar chrome or fake online dots). |
| **Loading** | Initial `GET /projects/[id]/presence` fetch and `/api/projects/:id/ws` subscription connect quietly in the background with zero layout shift in `PreviewBar` and without blocking workspace actions. |
| **Error** | If the live WebSocket disconnects, peer cursors clear immediately and a subtle non-blocking banner/pill reads "Live presence paused — reconnecting…" (zero raw socket close codes or HTTP numbers), restoring avatars and follow state automatically on reconnect. If a followed teammate leaves, following stops cleanly with a brief `Toast` ("Sari left the workspace."). |
| **Populated** | `PreviewBar` displays up to 4 teammate avatars (clean ring without opaque cutout artifacts) plus `+N`; activating opens a `Popover` listing every active person, where they are looking, and a **Follow** toggle; live `PeerCursor` overlays render name + peer tint (honoring `prefers-reduced-motion` with crisp opacity updates instead of slide interpolation); a quiet typing indicator appears above chat when someone is drafting. |
| **Mobile** | Compact avatar stack (`<=2` avatars + `+N` on narrow `320px–390px` screens so the project title and emerald `Publish` never clip) in the mobile `PreviewBar`; tapping opens a `Dialog` bottom sheet with `>=44px` **Follow** rows; active follow bar docks cleanly above the bottom chrome with a `>=44px` **Stop following** button and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: presence stack in `PreviewBar` (up to 4 avatars + `+N`), anchored `Popover` roster, live name-tagged cursors over preview/design/code stages, and quiet bottom-center follow pill.
- Tablet `820×1180`: same presence stack and anchored `Popover`, keeping cursors clipped strictly inside the stage bounds.
- Mobile `390×844` and `320px` reflow: compact presence button (`>=44px` hit target) opening a bottom `Dialog` sheet, non-overlapping follow pill, zero horizontal overflow.

## Components
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Ported from `$lib/ds`: teammate presence stack, follow banner, and cursor overlay rebuilt on `$lib/ui/` tokens (`--nv-surface`, `--nv-border`, `--nv-accent`) with reduced-motion support.
- New in `$lib/ui`: none (single-use workspace presence strip and cursor overlay stay beside `/(app)/projects/[id]` until a second route needs them).
- Route-local: `PresenceStrip`, `PeerCursor` overlay, and WebSocket `Focus` / `FollowSync` synchronization loop.

## Backend boundary
- Presence roster and heartbeats use `GET|POST|DELETE /api/projects/:id/presence` (45 s TTL, `view` in `preview | design | code | terminal`, `path`), typing pings use `POST /api/projects/:id/typing`, and real-time frames flow over `/api/projects/:id/ws` (`where`, `typing`, `cursor`, `focus`, `follow_sync`).
- Live follow-line in Code view (`path` + 1-based `line`), Design canvas camera (`pan_x`, `pan_y`, `zoom`, `wx`, `wy`), and Preview viewport (`device`, `scroll_x`, `scroll_y`, `preview_path`, `rx`, `ry`) are powered by live WebSocket `Focus` frames. Cold REST `GET /api/projects/:id/presence` stores only `view` and `path` (not `line`), so a follower opens the file immediately on join and jumps to the line once the teammate's live `Focus` frame arrives (cold REST `line` storage remains open in `frontend-new/BACKEND_TODO.md`).

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
