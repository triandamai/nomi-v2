# CHAT-10 — Open what the crew made: files, designs, decks and builds

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `session_files.rs`, `design_studio.rs`, `project_build.rs`, `deploy.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want generated files, Sora's designs, decks and videos, and Koda's build and deploy status to appear as cards I can open, so that every result is one tap away.

## Acceptance
- Files show type, size and download or open.
- Design, deck and video previews open their studio (BUILD-02, BUILD-03, BUILD-04).
- Build and deploy status cards update live and link to the app.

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
