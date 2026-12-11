# HOME-01 — Start from one calm composer

- **Status:** `designed`
- **Domain:** HOME
- **Routes:** `/(app)`
- **Backend:** `home.rs`, `sessions.rs`, `showcase.rs`, `model_options.rs`
- **Preview:** `/redesign`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder opening Nomi, I want one composer where I say what I want (app, deck or chat) and pick the model, so that I go from idea to work in seconds.

## Acceptance
- The composer is the first thing on Home and is focused on desktop.
- App, Deck and Chat modes change the button label ("Build app", "Create deck", "Ask Nomi").
- Starter chips and three community builds fill or remix a prompt.
- Submitting opens the right place: Build for apps and decks, Chat for questions.

## Happy path
1. Read the greeting ("What are we building, Budi?").
2. Choose App, Deck or Chat and a model.
3. Type a prompt or tap a starter chip.
4. Submit: apps and decks open Build (BUILD-01), questions open Chat (CHAT-01).
5. Or remix a community build (Kopi Senja POS, Kasir & Invoice UMKM, Bima Studio Portfolio).

## States
| State | Behaviour |
|---|---|
| **Empty** | First visit: greeting, composer, starter chips and community builds. The button stays disabled until there is text. |
| **Loading** | Not designed yet: community builds and recent apps while they load. |
| **Error** | Not designed yet: prompt failed to send (keep the draft) and community builds failed to load. |
| **Populated** | Workspace pill, "My apps" menu and recent work. |
| **Mobile** | Icon-only mode chips, stacked composer footer, sideways-scrolling starter chips, community grid 2 then 1 column. |

## Viewports
- Desktop 1280×800: shell rail plus a centred composer, 3 community cards.
- Tablet 820×1180: sidebar as overlay, 2-column cards.
- Mobile 390×844 and 320 reflow: full-bleed, tab bar, 1-column cards under 440px.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/shells/MobileTabBar.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/ModelPicker.svelte`
- `src/lib/ui/blocks/StarterChips.svelte`
- `src/lib/ui/blocks/CommunityCard.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/chrome` home composer parts.
- New in `$lib/ui`: none.
- Route-local: Home greeting and workspace pill.

## Notes from the preview
- Attach and voice are stubs in the preview (fixed sample file, toast only).

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
