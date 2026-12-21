# INBOX-01 — Handle everything that needs me in one inbox

- **Status:** `designed`
- **Domain:** INBOX
- **Routes:** `/(app)/inbox`
- **Backend:** `notifications.rs`, `approval_actions.rs`, `reminders.rs`
- **Preview:** `/redesign?view=inbox`
- **Flow:** `docs/ux/flows/INBOX-01-approvals-and-reminders.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want one inbox for crew approvals, reminders and updates, with the exact impact and cost, so that nothing waits on me unnoticed.

## Acceptance
- Filters: All, Needs you, Reminders, Updates; each row shows its kind and whether it is read.
- Approvals state what will happen and the cost before I approve.
- Quick reminders understand the time I type ("besok jam 9").
- An empty inbox says I am all caught up.

## Happy path
1. Open Inbox.
2. Filter to Needs you.
3. Open an item (app or chat) or tick it done.
4. Add a quick reminder.

## States
| State | Behaviour |
|---|---|
| **Empty** | Calm `"All caught up"` empty state with Nomi mascot and quick-reminder shortcut when no unread updates or pending approvals remain. |
| **Loading** | Skeleton `InboxRow` items while unread notifications, pending approvals, and scheduled reminders load. |
| **Error** | Plain-language `StateBanner` with Retry if notifications or approval actions fail to load. |
| **Populated** | "Bayar invoice Roastery Malabar · Rp 1.150.000", "Rekap mingguan BCA selesai · Rp 1.850.000 bersih". |
| **Mobile** | 100% `$lib/ui/` mobile Inbox inside `ChatWorkspaceShell` + `MobileDrawer`: floating `[=]` · `Inbox` · `[✓✓]` `[+]` topbar, sideways snap-scrolling filter tabs, Needs you cards, Today/Coming up timeline rows, Earlier disclosure, and v4 `Dialog` quick-reminder and row-action sheets (no bottom tab bar). |

## Viewports
- Desktop 1280×800: list in the stage.
- Tablet 820×1180: same.
- Mobile 390×844 and 320 reflow: full-width cards and timeline rows with floating topbar and slide-out `MobileDrawer` (no bottom tab bar).

## Components
- `src/lib/ui/blocks/InboxRow.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/inbox` rows and approvals.
- New in `$lib/ui`: none.
- Route-local: quick reminder form.

## Notes from the preview
- In the preview "Mark all read" also clears chat unread counts and every reminder is set for "Tomorrow 09:00".

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
