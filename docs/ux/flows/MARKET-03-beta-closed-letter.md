# MARKET-03 — Learn the beta closed and take your work

- **Status:** `building`
- **Domain:** MARKET
- **Routes:** `/(public)/beta-closed`
- **Backend:** `nomi-auth/src/beta.rs`, `routes/admin_waitlist.rs`, data export routes
- **Preview:** `/beta-closed`
- **Flow:** `docs/ux/flows/MARKET-03-beta-closed-letter.flow.json`
- **PR:** #523
- **E2E:** none yet

## User story
As a beta user after the public beta closes, I want a clear letter about what happened and my projects and data one click away, so that I know my work is still mine and that I'm first in line on 7 Feb 2027.

## Acceptance
- Signed-in non-staff users are sent here from any app route; staff and admins never are.
- The page reads as a letter from the team, not a maintenance notice: what the beta was, what we learned, why we're rebuilding, that they're at the front of the waitlist.
- Every project has its own "Download .zip"; "Prepare my data" starts the account export and shows its real progress.
- Published apps keep running, and the letter says so.
- Signing out and reading the manifesto are always available.

## Happy path
1. Budi Santoso signs in after the beta closed and lands on `/beta-closed`.
2. He reads the letter with the real beta counts (builders, apps, chats).
3. He downloads "Warung Kopi Budi" as a .zip and presses "Prepare my data".
4. He reloads later and downloads his data; he signs out.

## States
| State | Behaviour |
|---|---|
| **Empty** | No projects: "You didn't make any projects during the beta." Data export still offered. |
| **Loading** | Data export shows "Being prepared. Reload this page in a little while." |
| **Error** | Projects that fail to load say to reload; a failed export says to try again. |
| **Populated** | Project list with a download per project and "Download my data (size)". |
| **Mobile** | One column letter, downloads full width, 320 reflows without horizontal scroll. |

## Viewports
- Desktop 1280×800: letter column at a reading width, downloads in a panel beside the sign-off.
- Tablet 820×1180: letter then downloads, one column.
- Mobile 390×844 and 320 reflow: one column, full-width buttons.

## Components
- `frontend-new/src/lib/ui/shells/PublicShell.svelte`
- Route-local: `AuraStage` and `LaunchBadge` in `(public)/_components/`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none beyond MARKET-01's shell.
- Route-local: the letter layout.

## Verification
- [x] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
