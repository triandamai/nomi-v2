# HOME-02 — Chat with any crew member directly

- **Status:** `shipped`
- **Domain:** HOME
- **Routes:** `/(app)/chats`
- **Backend:** `sessions.rs`, `agents.rs`, `dynamic_agents.rs`
- **Preview:** `/redesign?view=crew`
- **Flow:** `docs/ux/flows/HOME-02-crew-list.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat.e2e.ts`

## User story
As a builder, I want a messenger-style list of my crew and project rooms with unread and "needs you" markers, so that I can talk to the right specialist.

## Acceptance
- Sections separate **Project rooms**, **Groups** (horizontal overlapping live mascots, up to 3), and **Crew** (pinned + core + custom crew with exact chosen mascot shape and colour tone).
- Rows show bare live mascots, chat title, preview, unread/pin markers, and time, with right-click context menus on desktop (Pin, Rename, Edit crew, Delete) and long-press v4 `Dialog` action sheets on mobile.
- Search filters threads, groups, and crew in real time and filter pills narrow by status, showing an honest empty state when nothing matches.
- Clicking `+` creates a new custom crew member (`NewAgentDialog`), and tapping any crew row resumes that crew member's bound 1:1 DM (CHAT-01).

## Happy path
1. Open Crew (`/(app)/chats`) from the desktop workspace rail (`[ Crew | App ]` switcher) or the phone slide-out drawer (`MobileDrawer`).
2. Browse **Project rooms**, **Groups** (server-hydrated multi-crew rooms with overlapping live mascots), and **Crew** (bound 1:1 DMs + custom crew with custom shapes/tones).
3. Filter by `All` / `Unread` or search by title; right-click on desktop (or long-press on mobile) to pin, rename, move, edit custom crew, or delete.
4. Tap a crew or group row to open that thread, or tap `+` to create a custom crew member (`HOME-05`).

## States
| State | Behaviour |
|---|---|
| **Empty** | Centered empty prompt with Nomi mascot and New chat button when no chats exist, or a clear "No chats match" state with Reset filter when search/filter finds nothing. |
| **Loading** | Instant SSR render with optimistic row updates on pin, rename, move, or delete; skeleton placeholders shown in the workspace search palette while querying `/search`. |
| **Error** | `StateBanner` (`kind="error"`) with plain human cause and a Retry button — zero raw HTTP status numbers or backend error slugs. |
| **Populated** | `[ Crew | App ]` sidebar switcher on desktop showing active chats on Home and full Project rooms / Groups / Crew roster on Chats, plus `PlanCard` usage and `⌘K` search palette. |
| **Mobile** | Full-height Crew hub with floating glassy `[=]` · `Crew` · `[+]` `[🔔]` topbar, `All | Active` pills, Groups (overlapping live mascots), Project rooms (2×2 cluster), Crew rows (live custom shapes/tones + long-press `Edit crew`), bottom-docked `Search or type @ to start a chat` pill, and 1:1 swipeable `MobileDrawer` (no 5-tab bottom bar). |

## Viewports
- Desktop 1280×800: 54px icon spine + 256px workspace rail + full chats index stage.
- Tablet 820×1180: collapsible workspace rail drawer + chats stage.
- Mobile 390×844 and 320 reflow: full-height Crew hub with floating topbar, bottom-docked `@` search pill, slide-out `MobileDrawer`, and swipe-to-dismiss v4 `Dialog` action sheets.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/shells/MobileTabBar.svelte`
- `src/lib/ui/blocks/PlanCard.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: chat list filtering, grouping, keyboard rename (`F2`), and move-to-project dialog behavior wired into v4 `ChatWorkspaceShell`.
- New in `$lib/ui`: swipe-to-dismiss mobile bottom sheet gesture on `Dialog.svelte`.
- Route-local: `src/routes/(app)/ChatWorkspaceShell.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
