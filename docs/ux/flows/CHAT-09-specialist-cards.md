# CHAT-09 — See specialist results as clear cards

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `reminders.rs`, `money.rs`, `connections.rs`, `project_activity.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder working with Dana (finance), Kala (reminders), Tara (Google Workspace), Raga (training) and Iris (data), I want their results as compact cards, so that I can act without reading paragraphs.

## Acceptance
- Each specialist result has one card shape with a title, the key figure and one action.
- Money uses Rp with dots (Rp 249.000); dates read 26 Jul 2026.
- Cards collapse to one column on a 390px phone.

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
