# INBOX-03 — Hand the crew work that repeats

- **Status:** `designed`
- **Domain:** INBOX
- **Routes:** `/(app)/schedule`
- **Backend:** `routines.rs`, `scheduler_worker.rs`
- **Preview:** `/ds?section=inbox-states`
- **Flow:** `docs/ux/flows/INBOX-03-routines.flow.json`
- **PR:** #677 (backend #676)
- **E2E:** `frontend-new/e2e/backend/routines.e2e.ts`

## User story
As a builder, I want the crew to do work on a schedule and tell me what they found, so that I stop doing the same check by hand.

## Acceptance
- A routine has a name, an instruction, one crew member and a schedule: once, every day, weekdays, every week or every month.
- It runs at the time I picked where I am.
- Results land in the Inbox and in the routine's own chat; a quiet routine speaks up only when something needs attention.
- A run that needs my approval waits, shows Needs your OK, and I can approve it from the job itself.
- I see who does what on which day, by day, week or month, and open a run to read what it came back with.
- I can test, pause, edit and delete it, and read its past runs.
- A test run says it uses my plan's tokens before it starts.

## Happy path
1. Open Schedule, under Chats in the menu, and pick a starter or press New routine.
2. Pick who does it, say what to do and when, then press Create routine.
3. See the job on that person's row, on the days they work.
4. Open a finished job and read what they came back with.
5. When someone needs an OK, open the job and approve it there.

## States
| State | Behaviour |
|---|---|
| **Empty** | A faint month calendar waiting to be filled, live mascots, "Hand the crew something to do on repeat", New routine and three starters that fill the form in. |
| **Loading** | Skeleton rows while the schedule reloads after an error. |
| **Error** | `StateBanner` with Retry that says routines still run on time. |
| **Populated** | A row per crew member across the week. Dana, Monday 08:00, "Unpaid invoices". Cards show the time and the name; what the crew came back with is in the opened job. |
| **Needs an OK** | The job and the crew member turn amber; the panel shows what will be sent, with Decline and Approve. |
| **Mobile** | Crew first, whoever needs you in front, then a week or month strip with mascots on their days and the picked day's work as a list. Panels open as sheets. |

## Viewports
- Desktop 1440×900 and 1280×800: the crew board by week, a month calendar or one day. A job opens in a panel over the right side, docked on very wide screens.
- Tablet 820×1180: the week strip and the day's work; the panel floats on the right.
- Mobile 390×844 and 320: the same strip, sheets, 44px actions.

## Components
- `src/lib/ui/blocks/WorkEntry.svelte`
- `src/lib/ui/blocks/StarterChips.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: `WorkEntry`, one job at a set time, with a short status only when it waits or failed. `ProfileMenu`, the account popup that replaces the icons at the foot of the menu. Icons all come from movingicons.dev. Routines never use ProjectCard's shape: a routine is work someone does, not an app.
- Shared with Projects and Inbox: `PageFrame`, a borderless title row and one centred 1080px column. The chat panel stays closed on these pages.
- Route-local: `WorkBoard`, `WorkMonth`, `WorkDay`, `WeekStrip`, `WorkToolbar`, `CrewCards`, `EmptyCalendar`, `SidePanel`, `RoutineOpened`, `CrewOpened`, `RoutineForm`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
