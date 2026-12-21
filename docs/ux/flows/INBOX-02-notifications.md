# INBOX-02 — Get calm notifications when work finishes or needs me

- **Status:** `proposed`
- **Domain:** INBOX
- **Routes:** `/(app)/inbox`, `/(app)/settings/notifications`
- **Backend:** `notifications.rs`, `devices.rs`
- **Preview:** `/settings/notifications`
- **Flow:** `docs/ux/flows/INBOX-02-notifications.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder running background builds and reminders, I want a notification when work finishes, needs input or fails, and control over which ones I get, so that I can step away.

## Acceptance
- Notification types can be switched on or off by channel (in-app, push, email).
- Every notification opens the exact place it is about.
- A daily summary email is optional.

## Happy path
1. While **Koda** finishes a build, **Kala** fires a scheduled reminder, **Tara**/**Sora**/**Iris** pauses on `awaiting_approval`, or **Nomi** synthesizes a background wakeup, a notification lands in `/(app)/inbox` (and optional push/email).
2. Click any notification row in `/inbox` to jump straight to the exact chat message, approval card, or project deployment.
3. Open `/(app)/settings/notifications` (`GET|PUT /api/notifications/settings`) to toggle In-App, Browser/Mobile Push, Email, Quiet Hours (WIB), and optional daily digest per category.

## States
| State | Behaviour |
|---|---|
| **Empty** | No registered push devices yet shows a calm one-tap "Enable push on this browser" row alongside active in-app and email switches. |
| **Loading** | Channel switches update optimistically with subtle saving state; inbox pagination loads without layout shift. |
| **Error** | If browser push permission is blocked or saving settings fails, a plain-language `StateBanner` explains how to re-enable notifications and restores the previous switch state. |
| **Populated** | Category matrix (Approvals & Needs You, Build & Deploy Updates, Kala Reminders, Daily Digest) with per-channel switches and Quiet Hours schedule. |
| **Mobile** | 390px single-column grouped `SettingRow` switches (`min-height: 44px`) inside `SettingsShell` with back link to Settings / Inbox. |

## Viewports
- Desktop 1280×800: `SettingsShell` (`820px` column) for `/settings/notifications` and split stage for `/inbox`.
- Tablet 820×1180: single-column settings matrix with aligned channel toggles.
- Mobile 390×844 and 320 reflow: stacked category cards with 44px switch rows and zero horizontal overflow.

## Components
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/blocks/InboxRow.svelte`
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/primitives/Select.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: notification toggles moved to `SettingsShell`, `SettingRow`, and `Switch`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/settings/notifications/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
