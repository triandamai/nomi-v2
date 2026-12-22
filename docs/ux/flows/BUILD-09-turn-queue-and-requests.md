# BUILD-09 — Take turns with Koda and approve publishes together

- **Status:** `shipped`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `turn_queue.rs`, `publish_requests.rs`, `realtime.rs`
- **Preview:** `/redesign?view=build`
- **Flow:** `docs/ux/flows/BUILD-09-turn-queue-and-requests.flow.json`
- **PR:** `#640`
- **E2E:** `frontend-new/e2e/build-flow.e2e.ts`

## User story
As a team sharing one app, I want prompts to Koda to queue in order and publishing to need an owner's approval, so that we never overwrite each other.

## Acceptance
- `TurnQueueTray.svelte` shows whose prompt runs now and who is next; waiting asks can be promoted (**Move first**) or cancelled (**Remove**).
- A publish request names who asked, optional note, and changed file count; project admins approve or decline inside `ApprovalCard.svelte`.
- Ephemeral teammate cursor-chat bubbles are deferred until backend `cursor_chat` lands (never stubbed or faked).

## Happy path
1. While one builder's prompt is running with Koda in `/(app)/projects/[id]`, another teammate sends a prompt; it joins **Asks in line** (`TurnQueueTray.svelte`) above `PromptComposer` showing `running` (`tabular-nums` elapsed time), `next`, and waiting asks with author names.
2. Promote a waiting ask (**Move first**) or cancel one (**Remove**) before Koda starts it; teammates update live via `QueueChanged`.
3. A non-admin builder submits **Ask to publish** with an optional note; the backend snapshots changed files and linked ask.
4. Project admins review the pending `ApprovalCard.svelte` and click **Approve & publish** or **Decline**; the requester can **Cancel request** while pending.

## States
| State | Behaviour |
|---|---|
| **Empty** | When Koda is idle and no prompts are waiting, `TurnQueueTray.svelte` collapses completely to zero height so chat stays calm. When no publish requests are pending, the Requests panel shows `StateBanner` (`empty`) ("No publish requests waiting — teammates without publish access can ask an admin here."). |
| **Loading** | Initial queue (`GET /projects/[id]/queue`) and requests (`GET /projects/[id]/requests`) load quietly with zero layout shift. Triggering **Move first**, **Remove**, **Ask to publish**, **Approve & publish**, or **Decline** sets `loading` (`aria-busy`) only on that action button. |
| **Error** | If reordering/cancelling fails because Koda already started that prompt, or if updating a publish request fails, a plain human `Toast` or `StateBanner` (`error`) explains why ("Koda already started that ask." / "Couldn't update that publish request right now. Try again.") — zero raw HTTP status numbers or backend error slugs — and resyncs the list. |
| **Populated** | Collapsible **Asks in line** tray above `PromptComposer` showing running ask (author + `tabular-nums` timer), `Next`, and waiting asks with **Move first** / **Remove**; pending publish requests render as `ApprovalCard.svelte` with requester, note, changed files, and **Approve & publish** / **Decline** (admins) or **Cancel request** (requester). |
| **Mobile** | Above the mobile composer, the queue condenses to a single `>=44px` summary pill ("2 asks waiting · Sari running") opening a `Dialog` bottom sheet with `>=44px` **Move first** / **Remove** buttons; publish requests open in a `Dialog` bottom sheet with `@container (max-width: 440px)` 50/50 `Decline` / `Approve` footers, `>=16px` note textarea, and zero horizontal overflow at `390×844` and `320px`. |

## Viewports
- Desktop `1280×800`: compact `TurnQueueTray.svelte` docked cleanly above `PromptComposer` inside the resizable Chat Pane of `AppShell.svelte`; pending publish requests appear inside Deployments/Requests and via `ApprovalCard.svelte`.
- Tablet `820×1180`: same chat-docked queue strip beside the inline `~450px` Workspace Stage and centered `Dialog` sheet for publish requests.
- Mobile `390×844` and `320px` reflow: single-line `>=44px` queue pill opening a bottom `Dialog` sheet; adaptive 50/50 action footers on publish requests; `>=16px` inputs; zero overflow.

## Components
- `src/lib/ui/shells/AppShell.svelte`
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
- Rebuilt on v4 `$lib/ui/` inside `src/routes/(app)/projects/[id]/components/TurnQueueTray.svelte` using `ApprovalCard.svelte`, `StateBanner.svelte`, and `Dialog.svelte`.
- New in `$lib/ui`: none.
- Route-local: `TurnQueueTray.svelte` above `PromptComposer` and publish-request sheet actions inside `/(app)/projects/[id]`.

## Backend boundary
- Turn queue uses `GET /api/sessions/:id/queue`, `POST /api/sessions/:id/queue/:job_id/first`, and `DELETE /api/sessions/:id/queue/:job_id` (`turn_queue.rs`) plus `QueueChanged` live stream events.
- Publish requests use `GET|POST /api/projects/:id/deploy/requests` and `POST /api/projects/:id/deploy/requests/:request_id` (`approve | decline | cancel`, `publish_requests.rs`) plus `publish_request.changed` live events.
- **Omitted until backend lands:** ephemeral teammate cursor-chat bubbles next to live cursors are intentionally omitted (never stubbed or faked) because `ProjectClientFrame` in `backend/crates/nomi-server/src/routes/project_presence.rs` supports only `where | typing | cursor | focus | follow_sync` (recorded in `frontend-new/BACKEND_TODO.md` under *Ephemeral teammate cursor-chat bubbles*).

## Verification
- [x] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
