# CHAT-11 — Understand when a reply fails or stops

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `sessions.rs`, `message_retry.rs`, `usage.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-11-honest-failures.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat.e2e.ts`

## User story
As a builder, I want a partial error, a stop, a provider outage or running out of credits mid-reply to be explained in plain words with the next step, so that I never guess what happened.

## Acceptance
- A partial reply keeps what was written and marks clearly where it stopped (`RunStateCard kind="stopped"` or `kind="failed"`).
- Each failure names the cause in plain human language (stopped by you, provider unavailable, out of credits, boundary reached) and offers the exact next action (`Retry`, `Switch model`, `Top up`, `Resume`).
- Raw HTTP status codes (`429`, `500`, `502`) and internal backend slugs (`ERR_*`, `preview_failed`) are never rendered in user-facing UI.

## Happy path
1. Press Stop (`Escape` or Stop button) mid-reply, or encounter a provider/quota failure.
2. Partial output remains intact above a calm v4 `RunStateCard` explaining what happened and offering the exact recovery button.
3. Click `Retry` (or `Continue` / `Top up` / `Switch model`) to recover without losing context or composer draft.

## States
| State | Behaviour |
|---|---|
| **Empty** | Healthy completed turns render zero error/recovery chrome. |
| **Loading** | Live retry countdown (`phase === 'retrying'`) shows plain waiting copy while automatic backoff runs. |
| **Error** | `RunStateCard` (`failed`, `quota`, `boundary`, `stopped`) with plain human headline, concise detail, and primary recovery CTA — zero raw error codes. |
| **Populated** | Partial text preserved above `RunStateCard`; boundary notices (`kind="boundary"`) explain limits calmly without alarm styling. |
| **Mobile** | Full-width card inside the mobile thread with 44px full-width or 50/50 footer buttons via `@container (max-width: 440px)`. |

## Viewports
- Desktop 1280×800: structured inline `RunStateCard` inside the 720px thread with right-aligned recovery buttons.
- Tablet 820×1180: same inline recovery card.
- Mobile 390×844 and 320 reflow: full-width recovery card with stacked 44px touch buttons and zero horizontal overflow.

## Components
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: replaced legacy `FailedReply` and `PhoneErrorCard` in `ChatView.svelte` and `BoundaryBlock` / `CompactedNotice` in `ReplyBlocks.svelte` with unified v4 `RunStateCard`.
- New in `$lib/ui`: `RunStateCard.svelte` (`failed`, `stopped`, `quota`, `boundary`, `compacted` kinds).
- Route-local: `src/lib/chat/ChatView.svelte`, `src/lib/chat/ReplyBlocks.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
