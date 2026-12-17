# HOME-03 — Jump anywhere with ⌘K

- **Status:** `building`
- **Domain:** HOME
- **Routes:** `/(app)`
- **Backend:** `search.rs`
- **Preview:** `/redesign`
- **Flow:** `docs/ux/flows/HOME-03-command-palette.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/search.e2e.ts`

## User story
As a fast builder, I want ⌘K to jump to any crew member, chat, app or setting, so that I never hunt through menus.

## Acceptance
- ⌘K / Ctrl+K opens the palette from every signed-in page; Escape closes it and restores focus.
- Results cover live server search (Chats, Memory, Files via `/search?q=`), recent apps, crew threads, and settings pages, grouped.
- "Nothing found for “…”" appears when nothing matches.
- Fully usable with the keyboard (`↑`/`↓`/`Enter`/`Esc`); a bottom sheet on phones.

## Happy path
1. Press ⌘K or tap Search.
2. Type part of a name or topic.
3. Move with arrow keys and press Enter to open.

## States
| State | Behaviour |
|---|---|
| **Empty** | Recent apps, crew threads, and settings quick-jumps before typing; "Nothing found for “…”" when a query has no matches. |
| **Loading** | Debounced 250ms live `/search?q=` lookup with inline status label and `Skeleton` rows. |
| **Error** | Inline alert with plain-language message and Retry button (never exposes raw status codes). |
| **Populated** | Live server results (Chats, Memory, Files) followed by matching local Apps and Settings pages. |
| **Mobile** | Bottom sheet with 16px search input and 44px touch rows. |

## Viewports
- Desktop 1280×800: centred modal.
- Tablet 820×1180: centred modal.
- Mobile 390×844 and 320 reflow: bottom sheet.

## Components
- `src/lib/ui/shells/CommandPalette.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/navigation` search.
- New in `$lib/ui`: none.
- Route-local: none.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
