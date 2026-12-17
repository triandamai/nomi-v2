# CHAT-07 — Keep working on a weak connection

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `realtime.rs`, `sessions.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-07-weak-connection.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat.e2e.ts`

## User story
As a builder on mobile data, I want an honest offline banner, queued messages and one-tap retry, so that I never lose a draft.

## Acceptance
- Going offline shows a calm status banner (`StateBanner kind="offline"`) without exposing network error codes; coming back online flushes queued messages automatically.
- Messages sent while offline or when a request drops stay queued in local outbox with a clear pending status and one-tap retry.
- Composer drafts survive reloads, tab switches, and session expiry reconnects.

## Happy path
1. Type a message in `/(app)/chat/[id]` while offline or on an unstable link.
2. Hit Send; the message queues safely in `outbox.ts` and renders as a pending turn while the offline notice explains delivery is waiting.
3. Reconnect; `ChatView` automatically flushes the outbox, reloads missed messages on WebSocket reconnect, and clears the offline notice.

## States
| State | Behaviour |
|---|---|
| **Empty** | Normal connected state displays zero connection chrome. |
| **Loading** | Reconnecting WebSocket state silently catches up missed turns once the socket reopens. |
| **Error** | Offline notice or failed send card (`RunStateCard`) with plain human explanation and one-tap Retry; user draft is always preserved. |
| **Populated** | Queued user turns with clear pending indicator and automatic flush on `window.online`. |
| **Mobile** | Compact full-width offline notice above composer and `PhonePendingMessage` indicator with zero layout shift. |

## Viewports
- Desktop 1280×800: top/composer-anchored offline banner inside the 720px thread column.
- Tablet 820×1180: same inline banner and pending turns.
- Mobile 390×844 and 320 reflow: compact single-column notice and touch-friendly retry actions.

## Components
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: existing `outbox.ts`, `draft.ts`, and `connectChat` reconnect reload logic retained with v4 `RunStateCard` and `StateBanner` surfaces.
- New in `$lib/ui`: `RunStateCard.svelte` for plain-language send/reconnect failures without raw HTTP codes.
- Route-local: `src/lib/chat/ChatView.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
