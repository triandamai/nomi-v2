# HOME-05 — Create and tune my own crew member

- **Status:** `proposed`
- **Domain:** HOME
- **Routes:** `/(app)/settings/crew`
- **Backend:** `crew_settings.rs`, `crew_skills.rs`, `dynamic_agents.rs`, `agent_permissions.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a power user, I want to create a crew member with its own personality, skills and tool permissions, so that it works the way my business does.

## Acceptance
- Create, edit and delete a custom crew member (up to the plan limit) with name, mascot colour and instructions.
- Each tool permission is a clear switch with what it allows.
- Changes show which chats they affect; deleting asks for confirmation.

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
