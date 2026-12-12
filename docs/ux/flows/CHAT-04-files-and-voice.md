# CHAT-04 — Attach files or speak, with honest limits

- **Status:** `proposed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `attachment_uploads.rs`, `attachment_estimate.rs`, `attachments.rs`, `voice.rs`, `session_files.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to attach files and images or record voice and see size limits, cost and errors up front, so that uploads never fail silently.

## Acceptance
- Each attachment shows name, size, upload progress and a remove button.
- Limits and estimated cost appear before sending large files.
- A failed upload can be retried without re-picking the file.
- Voice notes show duration and the transcript before sending.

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
