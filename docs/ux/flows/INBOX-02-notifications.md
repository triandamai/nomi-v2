# INBOX-02 — Get calm notifications when work finishes or needs me

- **Status:** `proposed`
- **Domain:** INBOX
- **Routes:** `/(app)/inbox`, `/(app)/settings/notifications`
- **Backend:** `notifications.rs`, `devices.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/INBOX-02-notifications.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder running background builds and reminders, I want a notification when work finishes, needs input or fails, and control over which ones I get, so that I can step away.

## Acceptance
- Notification types can be switched on or off by channel (in-app, push, email).
- Every notification opens the exact place it is about.
- A daily summary email is optional.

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
