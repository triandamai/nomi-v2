# SET-09 — Find an answer or ask the team

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/docs`, `/docs/[slug]`, `/(app)/settings/help`
- **Backend:** `docs.rs`, `help.rs`, `support.rs`
- **Preview:** `/docs`
- **Flow:** `docs/ux/flows/SET-09-docs-help-and-community.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-help.e2e.ts`

## User story
As a Nomi user who is stuck, I want to find an article or write to the team, so that I can carry on.

## Acceptance
- Documentation, Help and Community are in the account menu and the phone settings.
- Documentation is public, in English and Indonesian, and shows only articles an admin put there.
- Help suggests articles while the person writes, and sends the rest to the team.
- A reply lands in the Inbox and in the conversation.
- Community opens the link set in Admin › Configuration, and is hidden until there is one.

## Happy path
1. Open Help and write what’s going on.
2. Read a suggested article, or press Send.
3. An admin replies in Admin › Support.
4. Open the reply from the Inbox.

## States
| State | Behaviour |
|---|---|
| **Empty** | Only the box; no messages yet. |
| **Loading** | Rows shaped like the section. |
| **Error** | The box says why the message wasn’t sent and keeps the text. |
| **Populated** | Articles by section; messages with their status. |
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
- `src/lib/ui/primitives/Prose.svelte`
- `src/lib/ui/shells/PublicShell.svelte`
- `src/lib/ui/blocks/ProfileMenu.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `docs/*`, `settings/help/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured and verified in `/flows`
