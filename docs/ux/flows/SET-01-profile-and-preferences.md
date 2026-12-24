# SET-01 — Set my profile, language and theme

- **Status:** `designed`
- **Domain:** SET
- **Routes:** `/(app)/settings`, `/(app)/settings/general`, `/(app)/settings/profile`, `/(app)/settings/preferences`
- **Backend:** `profile.rs`, `settings.rs`, `account.rs`, `devices.rs`
- **Preview:** `/settings/profile`
- **Flow:** `docs/ux/flows/SET-01-profile-and-preferences.flow.json`
- **PR:** #681 (backend #680)
- **E2E:** `e2e/backend/settings-general.e2e.ts`, `e2e/backend/settings-profile.e2e.ts`

## User story
As a user, I want to set my name, photo, language, theme and sign-in, so that Nomi feels like mine and stays safe.

## Acceptance
- Theme, language and time zone save as they’re picked.
- The account menu switches between System, Light and Dark in place, and says how much of the plan is used.
- Leaving with a typed name unsaved asks first.
- Changing the email, password or closing the account asks for the password or an emailed code.
- Any other device can be signed out, one at a time or all at once.
- All my data can be exported, and a closed account can come back for 30 days.

## Happy path
1. Open Settings from the profile menu: it opens over the page.
2. Preferences: pick a theme, a language and a time zone.
3. Profile: change the name and photo, Save.
4. Account: change the email with the code sent to the new address.
5. Close it: the page underneath is as it was.

## States
| State | Behaviour |
|---|---|
| **Empty** | Profile with only the email from sign-up. |
| **Loading** | Rows shaped like the section while it loads. |
| **Error** | The field keeps what was typed and says what’s wrong; a section that can’t load offers Try again. |
| **Populated** | Budi Santoso, dark theme, three devices. |
| **Mobile** | A list of sections, then each on its own screen. |

## Viewports
- Desktop 1280×800: a large popup over the page the person was on, sections on the left.
- Tablet 820×1180: the same popup, narrower.
- Mobile 390×844 and 320 reflow: each section is its own screen with a way back.

## Components
- `src/routes/(app)/SettingsPopup.svelte`
- `src/lib/ui/blocks/ProfileMenu.svelte`
- `src/lib/ui/blocks/ThemeSwitch.svelte`
- `src/lib/ui/blocks/SettingsScreen.svelte`
- `src/lib/ui/blocks/SettingsGroup.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/blocks/ConfirmDialog.svelte`
- `src/lib/ui/blocks/Face.svelte`
- `src/lib/ui/blocks/OtpInput.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: `SettingsScreen`, `SettingsGroup`, `SettingRow`, `ConfirmDialog`, `Face`.
- Route-local: `SettingsPopup.svelte`, `settings/ProofFields.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
