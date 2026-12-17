# New Design System (`$lib/ui/`) & `/redesign` Direction Only (Critical)

Whenever a task takes a user story (`HOME-*`, `CHAT-*`, `BUILD-*`, `APPS-*`, `INBOX-*`, `SET-*`, `AUTH-*`) into production, the implementation **must** follow the `/redesign` product direction and be built **100% on Design System v4 (`$lib/ui/`)**.

## Forbidden on v4 routes (`data.v4 = true`)
- Never import or render legacy old-app UI components from `$lib/ds/` (such as `ChatComposer`, `PhoneComposer`, `ChatListRow`, `PhoneChatRow`, `LargeTitle`, `Fab`, `ProjectEmpty`, `MoveDialog`, `ShareDialog`, `BottomSheet`, `Menu`, `Search`, `Segmented`, `Starters`, `PhoneStarters`, `NavBar`, `AgentReply`, `MessageUser`, `ReplyBar`, `LiveThinking`, `FileViewer`, `PhotoViewer`, `Button`, `Dialog`).
- Never mix old-app page chrome or list layouts onto a route that has a `/redesign` direction (for example, Crew Messenger split rail + Aura composer + inline crew pills for Chat).

## Permitted shared primitives from `$lib/ds/`
Only the 3 foundational primitives explicitly whitelisted in `uxFlowLint.test.ts` may be imported from `$lib/ds/`:
1. `$lib/ds/agents/Mascot.svelte`
2. `$lib/ds/agents/crew`
3. `$lib/ds/foundations/Icon.svelte`

(Non-UI utility/state modules like `toasts.svelte` or `themeContext` are permitted only when no v4 equivalent exists yet.)

## Required instead
1. Follow the visual layout, interaction pattern, and hierarchy proven in `/redesign` and `/ds`.
2. Compose every screen from `$lib/ui/tokens.css`, `$lib/ui/primitives/*`, `$lib/ui/blocks/*`, and `$lib/ui/shells/*` (plus route-local v4 components styled exclusively with `--nv-*` tokens).
3. Wire all interactions directly to the real backend APIs and WebSocket feeds — never fall back to legacy `$lib/ds/` wrappers just to save wiring effort.
4. Keep every v4 route compliant with `uxFlowLint.test.ts` (`SHARED_DS_IMPORTS`) and `uiSystemLint.test.ts`.
