# HOME-03 — Jump anywhere with ⌘K

- **Status:** `designed`
- **Domain:** HOME
- **Routes:** `/(app)`
- **Backend:** `search.rs`
- **Preview:** `/redesign`
- **PR:** none yet
- **E2E:** none yet

## User story
As a fast builder, I want ⌘K to jump to any crew member, chat, app or setting, so that I never hunt through menus.

## Acceptance
- ⌘K / Ctrl+K opens the palette from every signed-in page; Escape closes it.
- Results cover crew, chats, apps, app tools and settings pages, grouped.
- "No results for …" appears when nothing matches.
- Fully usable with the keyboard; a bottom sheet on phones.

## Happy path
1. Press ⌘K or tap Search.
2. Type part of a name.
3. Move with arrow keys and press Enter to open.

## States
| State | Behaviour |
|---|---|
| **Empty** | Recent apps and crew before typing. |
| **Loading** | Not designed yet: server search results. |
| **Error** | Not designed yet. |
| **Populated** | Apps and crew chats filtered by name. |
| **Mobile** | Bottom sheet. Not designed yet: no-results message; tools are promised in the placeholder but not searchable. |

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
