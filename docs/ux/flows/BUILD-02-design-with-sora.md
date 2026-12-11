# BUILD-02 — Compare and pick a design with Sora

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/chat/[id]/design`
- **Backend:** `design_studio.rs`, `design_bridge.js`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want Sora to show a few design directions I can compare, revise and send to Koda, so that the app looks right before code is written.

## Acceptance
- Directions sit side by side with names and what differs.
- I can ask for a revision on one direction or pick it.
- Picking sends a versioned hand-off to Koda, shown in chat.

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
