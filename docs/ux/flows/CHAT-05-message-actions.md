# CHAT-05 — Copy, rate, edit, retry or delete a message

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `message_retry.rs`, `message_rerun.rs`, `message_delete.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want simple actions on each message (copy, like or dislike, edit, retry, delete), so that I fix a turn without starting over.

## Acceptance
- Actions sit in one quiet row under each reply and are reachable by keyboard.
- Editing my message re-runs from that point and keeps the old version reachable.
- Deleting asks for confirmation and says what else is removed.
- Dislike asks one optional question about what went wrong.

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
