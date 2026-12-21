# BUILD-09 — Take turns with Koda and approve publishes together

- **Status:** `proposed`
- **Domain:** BUILD
- **Routes:** `/(app)/projects/[id]`
- **Backend:** `turn_queue.rs`, `publish_requests.rs`, `realtime.rs`
- **Preview:** `/projects/p1`
- **Flow:** `docs/ux/flows/BUILD-09-turn-queue-and-requests.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a team sharing one app, I want prompts to Koda to queue in order and publishing to need an owner's approval, so that we never overwrite each other.

## Acceptance
- The queue shows whose prompt runs now and who is next; I can cancel mine.
- A publish request names who asked and what changes; owners approve or decline.
- Teammate chat bubbles show next to their cursor for a few seconds.

## Happy path
1. While **Koda** is executing a teammate's prompt on `/(app)/projects/[id]`, submit your next change; `POST /api/sessions/:id/queue` places your prompt in the ordered FIFO queue above the composer (`#2 · Queued after Siti`) with a one-click **Cancel** option.
2. When a non-admin builder clicks **Request publish** (`POST /api/projects/:id/deploy/requests`), the request records the version summary and notifies workspace owners/admins in both `/projects/[id]` and `/inbox`.
3. A project owner reviews the diff/version summary and clicks **Approve & publish**, triggering the live Cloudflare/Shipyard deployment (`BUILD-07`).

## States
| State | Behaviour |
|---|---|
| **Empty** | When no turn is running and no publish requests are pending, the composer sends directly to **Koda** with zero queue chrome. |
| **Loading** | Active turn header shows whose prompt **Koda** is building right now plus live thinking steps while queued items wait cleanly in order. |
| **Error** | If a queued turn or publish approval fails, a plain-language `StateBanner` preserves the prompt text or keeps the request open for retry. |
| **Populated** | Queue strip above `PromptComposer` listing active + pending teammate prompts (with **Cancel** on your own items) and an `ApprovalCard` in Deployments for pending `publish_requests`. |
| **Mobile** | Compact queue pill above the 390px mobile composer expanding into a bottom sheet, and 50/50 `Decline` + `Approve` 44px footer buttons on publish request cards. |

## Viewports
- Desktop 1280×800: inline queue strip above chat composer + publish approval card inside Deployments panel.
- Tablet 820×1180: same inline queue strip in 320px chat column.
- Mobile 390×844 and 320 reflow: collapsible queue pill and full-width mobile approval card.

## Components
- `src/lib/ui/blocks/ApprovalCard.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/OpsPanel.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: queue and publish-request banners consolidated onto `ApprovalCard` and `OpsPanel`.
- New in `$lib/ui`: none.
- Route-local: turn-queue strip in `src/routes/(app)/projects/[id]/WorkspacePage.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
