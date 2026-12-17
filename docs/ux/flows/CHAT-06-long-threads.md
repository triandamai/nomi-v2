# CHAT-06 — Keep long multi-crew threads under control

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `session_summarize.rs`, `sessions.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-06-long-threads.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat.e2e.ts`

## User story
As a builder in a long thread with several crew members, I want to see hand-offs, rename, pin or summarise the thread and stop everyone at once, so that I stay in charge.

## Acceptance
- Hand-offs between crew show who passed what to whom (`CrewActionCard`) and multi-crew threads hydrate server-side as named Groups with overlapping live mascots and a Group Members popover/sheet (`Add crew` / `Open 1:1 DM`).
- Compacted history shows as a clean single-line summary pill (`RunStateCard`).
- Rename (`F2` or menu), Pin, Move, Export, Share, and Delete live in the desktop header Chat options menu and mobile `MobileChatSheets` action sheet.
- Loading older messages preserves scroll position with zero jump, and `Jump to latest` is smoothly interruptible.

## Happy path
1. Scroll up in a long thread; `LoadingOlder` fetches earlier messages while keeping scroll offset anchored.
2. Scroll away from the bottom; the interruptible `Jump to latest` pill eases in (`180ms`) and immediately reverses if the user scrolls back down.
3. Open Chat options (`···`) in the desktop header or mobile nav bar to rename inline, pin to sidebar, move to a project, export Markdown, share, or delete with undo toast.
4. Press `Escape` or Stop while crew members are working to halt the active run.

## States
| State | Behaviour |
|---|---|
| **Empty** | Short threads hide pagination controls and keep the `Jump to latest` pill invisible with `pointer-events: none`. |
| **Loading** | Top loading indicator while prepending earlier turns without shifting the visible viewport. |
| **Error** | Inline retry banner if loading older messages fails — plain human copy, zero raw status codes. |
| **Populated** | Date dividers, unread divider, crew hand-off cards (`CrewActionCard`), compacted summary pill (`RunStateCard`), and full desktop/mobile chat options menu. |
| **Mobile** | Sticky phone header with Back to Chats, Chat options sheet (`Rename`, `Pin to top`, `Move`, `Export`, `Share`, `Delete`), and touch-friendly jump pill. |

## Viewports
- Desktop 1280×800: top `ctb-bar` with inline rename + popover options menu, collapsible rail, and anchored scroll thread.
- Tablet 820×1180: collapsible rail drawer + full top bar and options menu.
- Mobile 390×844 and 320 reflow: sticky nav bar + swipeable bottom sheet for chat options.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/blocks/CrewActionCard.svelte`
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `ChatHeader` context, `F2` rename, `MoveDialog`, and undoable delete toast preserved inside v4 `ChatWorkspaceShell` and `ctb-bar`.
- New in `$lib/ui`: `CrewActionCard.svelte` (`handoff` kind), `RunStateCard.svelte` (`compacted` kind), and always-mounted interruptible `cv-jump` transition in `ChatView.svelte`.
- Route-local: `src/routes/(app)/chat/[id]/+page.svelte`, `src/routes/(app)/ChatWorkspaceShell.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
