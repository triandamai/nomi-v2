# SET-03 — See and edit what Nomi remembers

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/memory`
- **Backend:** `memory.rs`, `personality.rs`, `profile_insights.rs`
- **Preview:** `/settings/memory`
- **Flow:** `docs/ux/flows/SET-03-memory-and-personality.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-memory.e2e.ts`, `e2e/backend/settings-crew.e2e.ts`

## User story
As a user, I want to see, correct or forget what the crew remembers and how Nomi sounds, so that I trust what it knows.

## Acceptance
- Each memory says what kind it is and who learned it.
- A forgotten memory can be undone for a moment.
- Learning can be switched off, and memory exported as a file.
- What Sora learned about design taste can be forgotten too.
- An earlier way Nomi sounded can be restored, on Nomi’s page under Crew.
- Each crew member has one page: its instructions, apps, skills and what it remembers.

## Happy path
1. Open Memory and read what the crew remembers.
2. Correct one, forget another.
3. Write the short profile the crew reads.
4. Turn off learning from past chats.

## States
| State | Behaviour |
|---|---|
| **Empty** | Nomi, and one line on what will appear here. |
| **Loading** | Rows shaped like the section. |
| **Error** | What failed is said, and nothing typed is lost. |
| **Populated** | A profile and a handful of memories. |
| **Mobile** | The same rows on their own screen. |

## Viewports
- Desktop 1280×800: a large popup over the page the person was on, sections on the left.
- Tablet 820×1180: the same popup, narrower.
- Mobile 390×844 and 320 reflow: each section is its own screen with a way back.

## Components
- `src/routes/(app)/SettingsPopup.svelte`
- `src/lib/ui/blocks/SettingsScreen.svelte`
- `src/lib/ui/blocks/SettingsGroup.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Textarea.svelte`
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/blocks/ConfirmDialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `settings/memory/DesignTasteSection.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
