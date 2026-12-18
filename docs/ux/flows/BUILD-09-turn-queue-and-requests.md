# BUILD-09 — Take turns with Koda and approve publishes together

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `turn_queue.rs`, `publish_requests.rs`, `realtime.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/BUILD-09-turn-queue-and-requests.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a team sharing one app, I want prompts to Koda to queue in order and publishing to need an owner's approval, so that we never overwrite each other.

## Acceptance
- The queue shows whose prompt runs now and who is next; I can cancel mine.
- A publish request names who asked and what changes; owners approve or decline.
- Teammate chat bubbles show next to their cursor for a few seconds (deferred until backend `cursor_chat` lands — see Backend boundary).

## Happy path
1. While one builder's prompt is running with Koda in `/(app)/projects/[id]`, another teammate sends a prompt; it joins the shared **Asks in line** strip above `PromptComposer` showing `running` (with `tabular-nums` elapsed time), `next`, and `queued` prompts with each author's name.
2. Any builder can promote a waiting ask to run next (**Move first**) or remove a waiting ask (**Remove**) before Koda starts it; all connected teammates see changes live via `QueueChanged`.
3. A non-admin builder finishes a change in the preview and submits **Ask to publish** with an optional note; the backend snapshots the changed files and linked ask.
4. Project admins see the pending request in an `ApprovalCard` (requester, note, changed file count, timestamp) and click **Approve & publish** (immediately starting a live publish) or **Decline**; the requester can also **Cancel request** while it is still pending.

## States
| State | Behaviour |
|---|---|
| **Empty** | When Koda is idle and no prompts are waiting, the turn-queue strip collapses completely to zero height so chat stays calm. When no publish requests are pending, the Requests panel shows `StateBanner` (`empty`) ("No publish requests waiting — teammates without publish access can ask an admin here."). |
| **Loading** | Initial queue (`GET /projects/[id]/queue`) and publish requests (`GET /projects/[id]/requests`) load quietly without layout shift. Triggering **Move first**, **Remove**, **Ask to publish**, **Approve & publish**, or **Decline** sets `loading` (`aria-busy`) only on that action while keeping the workspace responsive. |
| **Error** | If reordering or cancelling fails because Koda already started that prompt, or if sending/answering a publish request fails or loses connection, a plain human `Toast` or `StateBanner` (`error`) explains why ("Koda already started that ask." / "Couldn't update that publish request right now. Try again.") — zero raw HTTP status numbers or backend error slugs — and resyncs the latest queue/requests list. |
| **Populated** | Collapsible **Asks in line** tray above `PromptComposer` listing the running prompt (author + `tabular-nums` timer), `Next`, and waiting asks with **Move first** and **Remove** controls; pending publish requests render as `ApprovalCard` entries showing requester name, optional note, changed files summary, and **Approve & publish** / **Decline** (for admins) or **Cancel request** (for the requester), settling into a clear status badge once decided. |
| **Mobile** | Above the mobile composer, the queue condenses to a single `>=44px` summary pill ("2 asks waiting · Sari running") opening a `Dialog` bottom sheet with `>=44px` **Move first** / **Remove** buttons; publish requests open in a `Dialog` bottom sheet with adaptive `@container (max-width: 440px)` 50/50 `Decline` / `Approve` footers, `>=16px` note textarea, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: compact turn-queue strip docked cleanly above `PromptComposer` inside the chat column; pending publish requests appear in the Deployments/Requests panel and notify admins via `ApprovalCard`.
- Tablet `820×1180`: same chat-docked queue strip (`320px` column) and centered `Dialog` sheet for publish requests.
- Mobile `390×844` and `320px` reflow: single-line `>=44px` queue trigger opening a bottom `Dialog` sheet; adaptive 50/50 action footers on publish requests; `>=16px` inputs; zero overflow.

## Components
- `src/lib/ui/blocks/ApprovalCard.svelte`
- `src/lib/ui/blocks/ProgressBlock.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Textarea.svelte`
- `src/lib/ui/primitives/Toast.svelte`

## Design system decisions
- Ported from `$lib/ds`: queue list and publish-request rows rebuilt cleanly using `$lib/ui/blocks/ApprovalCard.svelte`, `StateBanner.svelte`, and `Dialog.svelte`.
- New in `$lib/ui`: none.
- Route-local: turn-queue strip above `PromptComposer` and publish-request sheet inside `/(app)/projects/[id]`.

## Backend boundary
- Turn queue uses `GET /api/sessions/:id/queue`, `POST /api/sessions/:id/queue/:job_id/first`, and `DELETE /api/sessions/:id/queue/:job_id` (`turn_queue.rs`) plus `QueueChanged` live stream events.
- Publish requests use `GET|POST /api/projects/:id/deploy/requests` and `POST /api/projects/:id/deploy/requests/:request_id` (`approve | decline | cancel`, `publish_requests.rs`) plus `publish_request.changed` live events.
- **Omitted until backend lands:** ephemeral teammate cursor-chat bubbles next to live cursors are intentionally omitted from the UI (never stubbed or faked) because `ProjectClientFrame` in `backend/crates/nomi-server/src/routes/project_presence.rs` currently supports only `where | typing | cursor | focus | follow_sync` (recorded in `frontend-new/BACKEND_TODO.md` under *Ephemeral teammate cursor-chat bubbles*).

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
