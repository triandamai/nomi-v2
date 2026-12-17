# SET-03 — See and edit what Nomi remembers

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/memory`
- **Backend:** `memory.rs`, `personality.rs`, `profile_insights.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/SET-03-memory-and-personality.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a user, I want to see, edit or delete what Nomi remembers about me and tune its personality, so that I trust what it knows.

## Acceptance
- Every remembered fact is listed with where it came from; each can be edited or deleted.
- Auto-memory can be switched off; export gives a JSON file.
- Personality changes can be rolled back.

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
