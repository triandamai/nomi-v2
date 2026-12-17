# HOME-04 — Switch between personal and client workspaces

- **Status:** `building`
- **Domain:** HOME
- **Routes:** `/(app)`, `/(app)/settings/workspaces`
- **Backend:** `orgs.rs`
- **Preview:** `/redesign`
- **Flow:** `docs/ux/flows/HOME-04-switch-workspace.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/settings-workspaces.e2e.ts`

## User story
As a builder working for myself and for clients, I want to switch workspaces quickly, so that each client's apps, crew and billing stay apart.

## Acceptance
- The current workspace is always visible; switching reloads apps, chats and plan for that workspace.
- The switcher lists every workspace I belong to and links to workspace settings.
- Lists, headers and counts reflect the active workspace everywhere.

## Happy path
1. Open the workspace pill on Home.
2. Pick "Personal" or "Warung Kopi Team".
3. Home, apps and inbox show that workspace.

## States
| State | Behaviour |
|---|---|
| **Empty** | Only "Personal" listed for a new user, plus link to workspace settings. |
| **Loading** | Workspace trigger enters `aria-busy` with "Switching workspace…" while `PUT /preferences/project-org` and `app:shell` + `app:projects` reload. |
| **Error** | Inline `StateBanner` explains the switch failed without raw error codes, keeping the previous workspace active. |
| **Populated** | Every workspace the user belongs to with role/member/project counts and active check mark. |
| **Mobile** | Workspace pill in Home top bar opens a native-feeling bottom sheet via `Popover` with 44px rows. |

## Viewports
- Desktop 1280×800: anchored popover from the workspace pill on Home.
- Tablet 820×1180: anchored popover from the workspace pill on Home.
- Mobile 390×844 and 320 reflow: workspace pill in Home top bar opens a bottom sheet via `Popover`.

## Components
- `src/lib/ui/primitives/Popover.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/chrome` workspace switcher.
- New in `$lib/ui`: none.
- Route-local: workspace pill.

## Notes from the preview
- In the preview switching only shows a toast; the Apps header always says "Personal workspace".

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
