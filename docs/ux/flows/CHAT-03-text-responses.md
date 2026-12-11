# CHAT-03 — Read text replies clearly: prose, code, tables and sources

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `sessions.rs`, `message_steps.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want every text reply (markdown, code and diffs, tables, citations) to read well on desktop and a 390px phone, so that I can use the answer straight away.

## Acceptance
- Markdown headings, lists and links render with the v4 type scale.
- Code blocks have copy and language; diffs show added and removed lines.
- Wide tables scroll inside their card, never the page.
- Sources show as a compact list that expands; each opens the source.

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
