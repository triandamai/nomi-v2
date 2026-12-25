# SET-04 — Connect and disconnect my tools

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/connections`
- **Backend:** `connections.rs`, `connections_catalog.rs`, `github.rs`, `tool_catalog.rs`, `apps.rs`, `nomi-tools-apps`
- **Preview:** `/settings/connections`
- **Flow:** `docs/ux/flows/SET-04-connections.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-connections.e2e.ts`

## User story
As a builder, I want to connect Google, GitHub, Hevy and design tools and see what each is for, so that the crew works with my real tools.

## Acceptance
- Every app in the OpenConnector directory can be searched and browsed by kind.
- Each app says what it’s for, and the account once connected.
- Disconnecting names who stops being able to use it.
- A refused key or token says why and isn’t kept.

## Happy path
1. Open Connections.
2. Search for Notion, press Connect and sign in there.
3. Connect GitHub with a token.
4. Add a design tool by its address.
5. Disconnect one, after reading what stops.

## States
| State | Behaviour |
|---|---|
| **Empty** | Every app with a Connect button. |
| **Loading** | The button is busy while the key is checked. |
| **Error** | The field says why the key was refused. |
| **Populated** | GitHub connected as budi-santoso. |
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
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Checkbox.svelte`
- `src/lib/ui/blocks/ConfirmDialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `settings/connections/AppsSection.svelte`, `settings/connections/DesignToolsMcpSection.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
