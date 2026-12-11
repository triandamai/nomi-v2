# SET-01 — Set my profile, language and theme

- **Status:** `designed`
- **Domain:** SET
- **Routes:** `/(app)/settings`, `/(app)/settings/general`, `/(app)/settings/profile`
- **Backend:** `profile.rs`, `settings.rs`
- **Preview:** `/redesign?view=settings`
- **PR:** none yet
- **E2E:** none yet

## User story
As a user, I want to set my name, photo, language (Bahasa Indonesia or English), theme and timezone, so that Nomi feels like mine.

## Acceptance
- Changes save with a visible confirmation; errors keep what I typed.
- Language and theme apply immediately without a reload.

## Happy path
1. Open Settings → General: theme, language, timezone (Asia/Jakarta, WIB).
2. Open Profile: full name, username, Save.

## States
| State | Behaviour |
|---|---|
| **Empty** | Profile with only the email from sign-up. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet: save failed, username taken. |
| **Populated** | Budi Santoso, Bahasa Indonesia, dark theme. |
| **Mobile** | Section nav becomes a sideways-scrolling row. |

## Viewports
- Desktop 1280×800: left section rail.
- Tablet 820×1180: section pills.
- Mobile 390×844 and 320 reflow: section pills, one column.

## Components
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Select.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/settings` and `$lib/ds/profile`.
- New in `$lib/ui`: none.
- Route-local: none.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
