# BUILD-08 — See who is here and where they are looking

- **Status:** `shipped`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `project_presence.rs`, `realtime.rs`, `project_members.rs`
- **Preview:** `/redesign?view=build`
- **Flow:** `docs/ux/flows/BUILD-08-presence-and-cursors.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a team building together, I want to see teammates' avatars and live, name-tagged cursors on the preview and canvas, and follow one of them, so that we work like in Figma.

## Acceptance
- `PresenceStrip.svelte` shows online teammate avatars at the top; more than four collapse into `+N` (`tabular-nums`).
- `PeerCursor.svelte` carries each teammate's name and peer tint, respects `prefers-reduced-motion`, and clears when they leave.
- **Follow** mirrors a teammate's active view, preview scroll, design camera, or code line until the user moves or stops following.

## Happy path
1. Open a shared project in `/(app)/projects/[id]` while teammates are active; up to four avatars appear in `PreviewBar` via `PresenceStrip.svelte`, with extras collapsed into `+N`.
2. Activate the avatar stack (`Popover` on desktop/tablet, `Dialog` bottom sheet on mobile) to see where each teammate is looking (`Preview`, `Design`, `Code`, or `Console`) and click **Follow**.
3. On the same view, each teammate's `PeerCursor.svelte` moves smoothly in their peer tint and disappears automatically when they leave.
4. While following, a quiet `Following <name>` banner with **Stop following** stays pinned until the user moves, switches file/view, or stops following.

## States
| State | Behaviour |
|---|---|
| **Empty** | When no teammates have the project open, `PresenceStrip.svelte` renders nothing so `PreviewBar` stays calm (zero empty avatar chrome or fake online dots). |
| **Loading** | Initial `GET /projects/[id]/presence` fetch and `/api/projects/:id/ws` subscription connect quietly in the background with zero layout shift in `PreviewBar` and without blocking workspace actions. |
| **Error** | If the live WebSocket disconnects, `PeerCursor.svelte` overlays clear immediately and a subtle non-blocking banner reads "Live presence paused — reconnecting…" (zero raw socket close codes or HTTP numbers), restoring avatars automatically on reconnect. If a followed teammate leaves, following stops cleanly with a `Toast` ("Sari left the workspace."). |
| **Populated** | `PresenceStrip.svelte` shows up to 4 avatars plus `+N`, anchored `Popover` roster with **Follow** toggles, live `PeerCursor.svelte` overlays (reduced-motion safe opacity updates), and a quiet typing indicator above chat when someone is drafting. |
| **Mobile** | Compact avatar stack (`<=2` avatars + `+N` at `320px–390px` so title and emerald `Publish` never clip) inside the 2-row `PreviewBar`; tapping opens a `Dialog` bottom sheet with `>=44px` **Follow** rows; active follow banner docks cleanly with `>=44px` **Stop following** and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: `PresenceStrip.svelte` in `PreviewBar` (up to 4 avatars + `+N`), anchored `Popover` roster, live `PeerCursor.svelte` overlays clipped inside the inline Workspace Stage, and quiet follow banner.
- Tablet `820×1180`: same presence stack inside `PreviewBar` over the inline `~450px` Workspace Stage with cursors clipped inside stage bounds.
- Mobile `390×844` and `320px` reflow: compact `>=44px` presence button opening a bottom `Dialog` sheet, non-overlapping follow banner, zero horizontal overflow.

## Components
- `src/lib/ui/blocks/PresenceStrip.svelte`
- `src/lib/ui/blocks/PeerCursor.svelte`
- `src/lib/ui/blocks/PreviewBar.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Promoted to `$lib/ui/blocks/` (`PresenceStrip.svelte`, `PeerCursor.svelte`) and shared across `BUILD-08` (`/(app)/projects/[id]`) and `BUILD-02` (`DesignStudio.svelte`).
- New in `$lib/ui`: none beyond existing `PresenceStrip.svelte` and `PeerCursor.svelte`.
- Route-local: WebSocket `Focus` / `FollowSync` synchronization loop inside `workspace.svelte.ts`.

## Backend boundary
- Presence roster and heartbeats use `GET|POST|DELETE /api/projects/:id/presence` (45 s TTL, `view` in `preview | design | code | terminal`, `path`), typing pings use `POST /api/projects/:id/typing`, and real-time frames flow over `/api/projects/:id/ws` (`where`, `typing`, `cursor`, `focus`, `follow_sync`).
- Live follow-line in Code view, Design canvas camera, and Preview viewport are powered by live WebSocket `Focus` frames. Cold REST `GET /api/projects/:id/presence` stores only `view` and `path` (not `line`), recorded in `frontend-new/BACKEND_TODO.md`.

## Verification
- [x] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
