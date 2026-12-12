# CHAT-11 — Understand when a reply fails or stops

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `sessions.rs`, `message_retry.rs`, `usage.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want a partial error, a stop, a provider outage or running out of credits mid-reply to be explained in plain words with the next step, so that I never guess what happened.

## Acceptance
- A partial reply keeps what was written and marks where it stopped.
- Each failure names the cause (stopped by you, provider down, out of credits) and offers retry or top-up.
- Credits are never charged for a reply that failed before any output.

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
