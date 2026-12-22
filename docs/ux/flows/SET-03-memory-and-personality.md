# SET-03 — See and edit what Nomi remembers

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/memory`
- **Backend:** `memory.rs`, `personality.rs`, `profile_insights.rs`
- **Preview:** `/settings/memory`
- **Flow:** `docs/ux/flows/SET-03-memory-and-personality.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a user, I want to see, edit or delete what Nomi remembers about me and tune its personality, so that I trust what it knows.

## Acceptance
- Every remembered fact is listed with where it came from; each can be edited or deleted.
- Auto-memory can be switched off; export gives a JSON file.
- Personality changes can be rolled back.
- What Sora learned about the person's design taste is listed in plain words, and each item can be forgotten after a confirm.

## Happy path
1. Open `/(app)/settings/memory` (`GET /api/memory`, `/api/memory/settings`, `/api/memory/profile`, `/api/personality/history`) to inspect profile facts seeded at `/first-run` (`AUTH-06`) alongside facts learned during crew chats.
2. Filter or search memories, edit a fact inline, delete outdated items, toggle **Auto-memory** on/off, or click **Export JSON** to download your memory archive.
3. Review or tune how Nomi sounds (backed by the **Personality** core sub-agent) and roll back to any earlier personality version in one click.
4. Under **What Sora learned about your taste** (`GET /api/memory/design`), see each direction picked and each comment Sora applied, with its subject, fonts, colour and date, then **Forget it** and confirm (`DELETE /api/memory/design/:id`).

## States
| State | Behaviour |
|---|---|
| **Empty** | New account with zero learned chat memories displays a calm explanation of how Nomi remembers helpful context and an **Add memory** button. |
| **Loading** | Skeleton memory rows while fetching facts and personality revision history. |
| **Error** | Plain-language `StateBanner` with Retry if loading, editing, or rolling back a memory fails, preserving unsaved edits in the dialog. |
| **Populated** | Searchable memory list showing each fact, category tag, provenance/date, Edit and Delete controls, Auto-memory switch, Export JSON button, and Personality version history with Roll back. |
| **Mobile** | 390px single-column memory cards with 44px action buttons and bottom-sheet Edit / Add memory `Dialog`. |

## Viewports
- Desktop 1280×800: `SettingsShell` (`820px` column) with top controls bar, memory cards, and Personality history section.
- Tablet 820×1180: full-width padded column inside Settings.
- Mobile 390×844 and 320 reflow: stacked cards withPhone back header and full-width bottom-sheet editor.

## Components
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: memory list and personality rollback rows built with `$lib/ui` `Card`, `SettingRow`, and `Dialog`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/settings/memory/+page.svelte`, and `DesignTasteSection.svelte` (built on `$lib/ui`: `Card`, `Button`, `Dialog`, `StateBanner`).

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
