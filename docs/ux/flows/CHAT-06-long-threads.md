# CHAT-06 — Keep long multi-crew threads under control

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `session_summarize.rs`, `sessions.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder in a long thread with several crew members, I want to see hand-offs, rename, pin or summarise the thread and stop everyone at once, so that I stay in charge.

## Acceptance
- Hand-offs between crew show who passed what to whom.
- Rename, pin and summarise are in the chat menu.
- "Stop all crew" stops every running agent in the thread.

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
