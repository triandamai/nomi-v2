# SYS-01 — Recover from maintenance, errors and limits

- **Status:** `proposed`
- **Domain:** SYS
- **Routes:** `/maintenance`
- **Backend:** `maintenance.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/SYS-01-recovery-screens.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a user hitting maintenance, a 404 or 500, or a credit or rate limit, I want an honest screen with a clear next step, so that I am never stuck.

## Acceptance
- Maintenance shows when Nomi is expected back.
- Not found and server errors keep the shell and offer a way back.
- Limits say which limit, when it resets and how to raise it.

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
