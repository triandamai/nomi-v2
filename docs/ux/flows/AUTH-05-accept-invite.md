# AUTH-05 — Join a workspace from an invite

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/(auth)/invite/[code]`
- **Backend:** `orgs.rs`, `auth.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As an invited teammate, I want to open an invite link and land in the shared workspace, so that I can start working with the team.

## Acceptance
- The invite shows who invited me, the workspace name and my role before I accept.
- If I am signed out I can sign in or register without losing the invite.
- Expired, used and revoked invites each explain what to do next.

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
