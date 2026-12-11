# CHAT-07 — Keep working on a weak connection

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `realtime.rs`, `sessions.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder on mobile data, I want an honest offline banner, queued messages and one-tap retry, so that I never lose a draft.

## Acceptance
- Going offline shows a banner within seconds; coming back hides it.
- Messages sent offline are queued with a clear "waiting to send" mark.
- Drafts survive reloads and reconnects.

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
