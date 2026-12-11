# HOME-04 — Switch between personal and client workspaces

- **Status:** `designed`
- **Domain:** HOME
- **Routes:** `/(app)`, `/(app)/settings/workspaces`
- **Backend:** `orgs.rs`
- **Preview:** `/redesign`
- **PR:** none yet
- **E2E:** none yet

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
| **Empty** | Only "Personal" listed for a new user. |
| **Loading** | Not designed yet: while the workspace switches. |
| **Error** | Not designed yet: switch failed. |
| **Populated** | Personal and Warung Kopi Team. |
| **Mobile** | Not designed yet: where the switcher lives on phones. |

## Viewports
- Desktop 1280×800: pill on Home.
- Tablet 820×1180: pill on Home.
- Mobile 390×844 and 320 reflow: not designed yet.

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
