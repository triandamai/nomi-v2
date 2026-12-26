# SET-06 — Manage a workspace, export my data or delete my account

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/workspaces`, `/(app)/settings/workspaces/[id]`, `/(app)/settings/legal`
- **Backend:** `orgs.rs`, `account.rs`, `legal.rs`, `project_export.rs`
- **Preview:** `/settings/workspaces`
- **Flow:** `docs/ux/flows/SET-06-workspace-data-and-account.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-workspace.e2e.ts`

## User story
As an owner, I want to run a workspace’s people and brand, and close it when it’s done, so that I stay in control.

## Acceptance
- People are invited, given a role and removed by name.
- A brand kit is saved once and used by the crew in new work.
- Closing a workspace needs its name typed, and only an owner can do it.
- The only owner can’t leave without handing it over.
- Export and account closing live under Account (SET-01).

## Happy path
1. Open Workspace settings.
2. Invite Siti Rahayu as an admin.
3. Add a brand kit with the logo and colors.
4. Under General, rename it, leave it or close it.

## States
| State | Behaviour |
|---|---|
| **Empty** | One workspace, only you in it. |
| **Loading** | Rows shaped like the section. |
| **Error** | A bad address is named; someone outside is told it isn’t theirs. |
| **Populated** | Three members and one pending invite. |
| **Mobile** | The same rows on their own screen. |

## Viewports
- Desktop 1280×800: a large popup over the page the person was on, sections on the left.
- Tablet 820×1180: the same popup, narrower.
- Mobile 390×844 and 320 reflow: each section is its own screen with a way back.

## Components
- `src/routes/(app)/SettingsPopup.svelte`
- `src/lib/ui/blocks/SettingsScreen.svelte`
- `src/lib/ui/blocks/SettingsGroup.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Tabs.svelte`
- `src/lib/ui/primitives/Select.svelte`
- `src/lib/ui/blocks/ConfirmDialog.svelte`
- `src/lib/ui/blocks/Face.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `WorkspaceBrandKitSection.svelte`, `WorkspaceSupportSection.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
