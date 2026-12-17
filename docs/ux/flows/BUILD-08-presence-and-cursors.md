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
Not designed yet.

## States
| State | Behaviour |
|---|---|
| **Empty** | Not designed yet. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet. |
| **Populated** | Not designed yet. |
| **Mobile** | Not designed yet. |

## Viewports
- Desktop 1280×800: not designed yet.
- Tablet 820×1180: not designed yet.
- Mobile 390×844 and 320 reflow: not designed yet.

## Components
None yet.

## Design system decisions
- Ported from `$lib/ds`: none yet.
- New in `$lib/ui`: none yet.
- Route-local: none yet.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
