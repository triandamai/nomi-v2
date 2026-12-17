# SET-04 — Connect and disconnect my tools

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/connections`
- **Backend:** `connections.rs`, `connections_catalog.rs`, `github.rs`, `tool_catalog.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/SET-04-connections.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to connect Google Workspace, GitHub, Hevy and custom MCP servers and see what each can do, so that the crew works with my real tools.

## Acceptance
- Each connection shows status, account and the permissions it grants.
- Disconnecting says which crew features stop working.

## Happy path
Not designed yet.

## States
| State | Behaviour |
|---|---|
| **Empty** | Not designed yet. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet. |
| **Populated** | Not designed yet. |
| **Mobile** | Not designed yet. |

## Viewports
- Desktop 1280×800: not designed yet.
- Tablet 820×1180: not designed yet.
- Mobile 390×844 and 320 reflow: not designed yet.

## Components
None yet.

## Design system decisions
- Ported from `$lib/ds`: none yet.
- New in `$lib/ui`: none yet.
- Route-local: none yet.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
