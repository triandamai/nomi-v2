# HOME-02 — Chat with any crew member directly

- **Status:** `designed`
- **Domain:** HOME
- **Routes:** `/(app)/chats`
- **Backend:** `sessions.rs`, `agents.rs`, `dynamic_agents.rs`
- **Preview:** `/redesign?view=crew`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want a messenger-style list of my crew and project rooms with unread and "needs you" markers, so that I can talk to the right specialist.

## Acceptance
- Groups: Needs you, Project rooms, Direct crew; empty groups hide, and an empty list says so.
- Rows show the bare mascot, role, last message and unread count.
- Search filters by name and shows "No crew or rooms match" when nothing matches.
- Tapping a row opens that chat (CHAT-01).

## Happy path
1. Open Crew.
2. See "Needs you" (Nomi: "Ready to publish Warung Kopi v3 live?"), project rooms and direct crew.
3. Filter All or Unread, or search.
4. Open a chat.

## States
| State | Behaviour |
|---|---|
| **Empty** | Not designed yet: "Direct crew" renders with nothing in it and a no-match search shows blank groups. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet. |
| **Populated** | Koda, Dana, Sora, Kala, Rena plus the warung-kopi room with a 4-mascot cluster. |
| **Mobile** | This list is the Crew tab on phones; desktop shows it in the sidebar. |

## Viewports
- Desktop 1280×800: list lives in the shell sidebar.
- Tablet 820×1180: sidebar overlay.
- Mobile 390×844 and 320 reflow: full-screen list with tab bar.

## Components
- `src/lib/ui/blocks/CrewRow.svelte`
- `src/lib/ui/blocks/PlanCard.svelte`
- `src/lib/ui/shells/MobileTabBar.svelte`
- `src/lib/ui/primitives/Segmented.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/chat` thread list parts.
- New in `$lib/ui`: none.
- Route-local: none.

## Notes from the preview
- The plan usage line ("62% credits used") is hard-coded in the preview.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
