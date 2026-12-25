# INBOX-01 — Handle everything that needs me in one inbox

- **Status:** `designed`
- **Domain:** INBOX
- **Routes:** `/(app)/inbox`
- **Backend:** `inbox.rs`, `notifications.rs`, `approval_actions.rs`
- **Preview:** `/redesign?view=inbox`
- **Flow:** `docs/ux/flows/INBOX-01-approvals-and-reminders.flow.json`
- **PR:** #677 (backend #676)
- **E2E:** `frontend-new/e2e/backend/inbox.e2e.ts`

## User story
As a builder, I want one inbox for what waits on me and what changed, so that nothing waits on me unnoticed.

## Acceptance
- Filters with counts: All, Needs you, Unread.
- Crew approvals, publish requests, workspace invites and project moves are answered in the row.
- Declining an approval can be undone; a move or a publish is confirmed first.
- Mark all read never clears something that needs an answer.
- Work on a schedule lives in Schedule (INBOX-03), not here.

## Happy path
1. Open Inbox.
2. Filter to Needs you.
3. Approve, join, accept or publish from the row.
4. Mark the rest read.

## States
| State | Behaviour |
|---|---|
| **Empty** | Live mascots and "All caught up"; a filter with nothing offers Show all. |
| **Loading** | Skeleton rows while the inbox reloads after an error. |
| **Error** | `StateBanner` with Retry; requests that fail alone leave the updates on screen. |
| **Populated** | "Sari Wulandari asked to publish Finflow", "Tara needs your OK". |
| **Mobile** | Drawer button, Inbox and Mark all read in the head; filters scroll sideways; answers are 44px and share the width. |

## Viewports
- Desktop 1280×800: rows in the same centred 1080px column as Projects and Schedule, chat panel closed.
- Tablet 820×1180: same.
- Mobile 390×844 and 320: answers move under the copy.

## Components
- `src/lib/ui/blocks/InboxRow.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Head, filters, cards and buttons take the Projects page's values.
- New in `$lib/ui`: none.
- Route-local: `FilterPills`, `InboxEmpty`. The page sits in `PageFrame`, shared with Projects and Schedule.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
