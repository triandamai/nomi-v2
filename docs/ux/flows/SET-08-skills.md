# SET-08 — Teach the crew a skill

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/skills`
- **Backend:** `crew_skills.rs`, `nomi-tools-skills`
- **Preview:** `/settings/skills`
- **Flow:** `docs/ux/flows/SET-08-skills.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-help.e2e.ts`

## User story
As someone who runs a small business, I want to add ready-made skills or teach my own, so that the crew does things my way.

## Acceptance
- Skills made by Nomi are ready to read and add in one press.
- One field takes a GitHub link to add, or words to make the skill in a chat with Nomi.
- Every skill can be read, switched off and removed.
- A skill can be switched per crew member on the member’s own page.

## Happy path
1. Open Settings › Skills.
2. Read Invoices and press Add.
3. Switch it off for one crew member.

## States
| State | Behaviour |
|---|---|
| **Empty** | The field and the skills ready to add. |
| **Loading** | Rows shaped like the section. |
| **Error** | The field says what’s wrong with the link. |
| **Populated** | Your skills with switches, then the ones left to add. |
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
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/primitives/Prose.svelte`
- `src/lib/ui/blocks/ConfirmDialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `settings/skills/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured and verified in `/flows`
