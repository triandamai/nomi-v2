# BUILD-09 — Take turns with Koda and approve publishes together

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `turn_queue.rs`, `publish_requests.rs`, `realtime.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/BUILD-09-turn-queue-and-requests.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a team sharing one app, I want prompts to Koda to queue in order and publishing to need an owner's approval, so that we never overwrite each other.

## Acceptance
- The queue shows whose prompt runs now and who is next; I can cancel mine.
- A publish request names who asked and what changes; owners approve or decline.
- Teammate chat bubbles show next to their cursor for a few seconds.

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
