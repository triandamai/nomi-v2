# SET-04 — Connect and disconnect my tools

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/connections`
- **Backend:** `connections.rs`, `connections_catalog.rs`, `github.rs`, `tool_catalog.rs`
- **Preview:** `/settings/connections`
- **Flow:** `docs/ux/flows/SET-04-connections.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to connect Google Workspace, GitHub, Hevy and custom MCP servers and see what each can do, so that the crew works with my real tools.

## Acceptance
- Each connection shows status, account and the permissions it grants.
- Disconnecting says which crew features stop working.

## Happy path
1. Open `/(app)/settings/connections` (`GET /api/connections`, `GET /api/connections/github`) to view built-in integrations and custom MCP servers.
2. Connect **Google Workspace** (unlocking **Tara** for Gmail, Calendar, Docs, Sheets, Drive), **GitHub** (OAuth or PAT, unlocking repo import in `APPS-02` and repo push export in `BUILD-07`), **Hevy** (unlocking **Raga** workout tracking), or add a **Custom MCP** endpoint for custom crew skills (`HOME-05`).
3. Click **Disconnect** on any linked account to review which crew actions pause (e.g. "Tara will no longer read Calendar or draft Gmail replies") before confirming token revocation.

## States
| State | Behaviour |
|---|---|
| **Empty** | Disconnected tools display clear scope badges (`Gmail`, `Repos`, `Workouts`), which crew agent uses them, and a single **Connect** button. |
| **Loading** | OAuth redirect or MCP capability handshake shows busy button state while verifying scopes and discovered tools. |
| **Error** | Expired OAuth token or unreachable MCP server renders a plain-language `StateBanner` with **Reconnect** and zero raw HTTP codes. |
| **Populated** | Connected cards show linked account identity (e.g. `budi@warungkopi.id`, `@budi-kopi`), granted scopes, active crew badges (**Tara**, **Koda**, **Raga**), and **Disconnect**. |
| **Mobile** | 390px single-column integration cards with scope chips in the card body and full-width 44px `Connect` / `Disconnect` footer buttons. |

## Viewports
- Desktop 1280×800: `SettingsShell` (`820px` column) with built-in integrations grid and Custom MCP list.
- Tablet 820×1180: single-column cards inside Settings.
- Mobile 390×844 and 320 reflow: stacked cards with bottom-sheet MCP / disconnect confirmation `Dialog`.

## Components
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: integration cards follow `$lib/ui` mobile-adaptive card footer geometry (scope badges in body, CTA in footer).
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/settings/connections/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
