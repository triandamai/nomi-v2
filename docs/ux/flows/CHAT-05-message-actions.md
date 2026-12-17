# CHAT-05 — Copy, rate, edit, retry or delete a message

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `message_retry.rs`, `message_rerun.rs`, `message_delete.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-05-message-actions.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat.e2e.ts`

## User story
As a builder, I want simple actions on each message (copy, like or dislike, edit, retry, delete), so that I fix a turn without starting over.

## Acceptance
- Actions sit in one quiet row under each reply (`ChatReplyBar`) and are reachable by keyboard, including regenerate styles (`Try again`, `Shorter`, `More detail`, `As a list`) and **With another model** switching on both desktop and mobile.
- Editing my message (`ChatMessageEditor` on desktop, `MobileMessageEditor` on mobile) re-runs from that point and keeps the old version reachable via version stepper (`1 / 2`).
- Deleting asks for confirmation and explains what else is removed.
- Dislike asks one optional question about what went wrong.

## Happy path
1. Hover or tab to a completed reply to reveal copy, like, dislike, retry/regenerate, and delete actions.
2. Click Like (`aria-pressed="true"`) or Dislike (opens optional feedback reason dialog/sheet).
3. Click Edit on the latest user turn to revise and re-run; step between versions with the version control.
4. Click Delete to inspect the impact preview dialog and confirm removal.

## States
| State | Behaviour |
|---|---|
| **Empty** | Message actions stay hidden while a turn is still streaming or empty. |
| **Loading** | Disabled action buttons with live busy state while rerunning or deleting a message. |
| **Error** | Plain human error toast or inline `RunStateCard` if edit/retry/delete fails, preserving draft text. |
| **Populated** | Quiet action bar under replies, inline message editor with version switcher on edited user turns, and confirmation dialogs. |
| **Mobile** | Long-press or tap actions open a touch-friendly bottom sheet with 44px targets and swipe-to-dismiss gesture. |

## Viewports
- Desktop 1280×800: quiet inline action bar under each turn + centered confirmation modal.
- Tablet 820×1180: same inline action bar with comfortable tap targets.
- Mobile 390×844 and 320 reflow: action sheet and bottom-anchored editor with zero clipped buttons.

## Components
- `src/lib/ui/blocks/ChatTurn.svelte`
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: replaced legacy `ReplyBar`, `MessageEditor`, `PhoneMessageEditor`, `PhoneActionBar`, and `PhoneDislikeSheet` on primary chat routes with pure v4 `$lib/ui/` components (`ChatReplyBar`, `MobileChatActionBar`, `MobileMessageEditor`, `MobileChatSheets`) and consistent token colors.
- New in `$lib/ui`: swipe-to-dismiss `Dialog.svelte` and `RunStateCard.svelte` for failed rerun recovery.
- Route-local: `src/lib/chat/ChatView.svelte`, `src/lib/chat/ChatReplyBar.svelte`, `src/lib/chat/MobileChatActionBar.svelte`, `src/lib/chat/MobileMessageEditor.svelte`, `src/lib/chat/MobileChatSheets.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
