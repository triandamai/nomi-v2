# SET-06 — Manage a workspace, export my data or delete my account

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/workspaces`, `/(app)/settings/workspaces/[id]`, `/(app)/settings/legal`
- **Backend:** `orgs.rs`, `account.rs`, `legal.rs`, `project_export.rs`
- **Preview:** `/settings/workspaces`
- **Flow:** `docs/ux/flows/SET-06-workspace-data-and-account.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As an owner, I want to manage members and billing of a workspace, export all my data (UU PDP) or delete my account clearly, so that I stay in control.

## Acceptance
- Members can be invited, changed and removed with clear roles.
- Export all data runs in the background and notifies when ready.
- Account deletion lists what is deleted, what is kept by law and when.

## Happy path
1. Open `/(app)/settings/workspaces` and select a workspace `/(app)/settings/workspaces/[id]` to rename it, invite teammates by email (`AUTH-05`), adjust member roles (`owner`, `admin`, `member`), or manage support access keys.
2. Open `/(app)/settings/legal` and click **Export all my data** (`POST /api/account/export`); `export_worker.rs` packages chats, memories, profile, and project files asynchronously into `nomi-data.zip` (available for 7 days via `GET /api/account/export/download` and notified in Inbox/email).
3. To leave Nomi, request an email verification code (`POST /api/account/delete/code`) and confirm `DELETE /api/account`: sessions revoke immediately, a 30-day restorable grace window starts, and `account_erasure.rs` permanently purges personal data afterward.

## States
| State | Behaviour |
|---|---|
| **Empty** | Personal workspace with no extra members shows a calm explanation of team workspaces and an **Invite member** CTA; never-requested data export shows ready-to-request card. |
| **Loading** | Background `nomi-data.zip` job displays `Preparing archive…` status badge with automatic refresh until download is ready. |
| **Error** | If the user is the sole owner of a shared workspace, deletion blocks with a clear human checklist asking to transfer or delete that workspace first (never raw `409 sole_owner`). |
| **Populated** | Workspace roster with role selectors and pending invites on `/settings/workspaces/[id]`, plus active `Download nomi-data.zip` link (with expiry date) and clear UU PDP retention/deletion table on `/settings/legal`. |
| **Mobile** | 390px single-column member cards, full-width 44px **Export data** button, and bottom-sheet verification dialog for account deletion. |

## Viewports
- Desktop 1280×800: `SettingsShell` (`820px` column) for workspaces list, member management, and legal portability controls.
- Tablet 820×1180: padded single-column layout with wrapping member action rows.
- Mobile 390×844 and 320 reflow: stacked cards and bottom-sheet confirmation dialogs.

## Components
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Select.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: workspace member management and UU PDP portability panels unified on `SettingsShell` and `Dialog`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/settings/workspaces/[id]/+page.svelte` and `src/routes/(app)/settings/legal/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
