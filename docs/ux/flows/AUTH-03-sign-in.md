# AUTH-03 — Sign in and pick up where I left off

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/sign-in`
- **Backend:** `auth.rs`, `google_auth.rs`
- **Preview:** `/redesign?view=auth`
- **PR:** none yet
- **E2E:** none yet

## User story
As a returning builder, I want to sign in with email or Google, so that I can resume my chats and apps.

## Acceptance
- Email and password, or Google, both land on the page the user came from.
- Wrong password, unknown email and locked account each have their own plain message.
- "Forgot password?" leads to AUTH-04 with the email carried over.

## Happy path
1. Open sign-in; the email field is focused.
2. Sign in with email and password, or "Continue with Google".
3. Land on Home (HOME-01) or the page that asked for sign-in.

## States
| State | Behaviour |
|---|---|
| **Empty** | Blank form with email focused. |
| **Loading** | Not designed yet: no submitting state on the button. |
| **Error** | Inline validation only ("Enter a valid email address", "Use at least 8 characters"). Not designed yet: wrong password, locked account, rate limit, offline. |
| **Populated** | Email remembered from the last sign-in (budi@warungkopi.id in the preview). |
| **Mobile** | Centred card up to 380px wide. Not designed yet: mobile tab bar must not show before sign-in. |

## Viewports
- Desktop 1280×800: centred card over the Nomi aura.
- Tablet 820×1180: same card, centred.
- Mobile 390×844 and 320 reflow: card fills the width with 16px gutters, inputs 16px+.

## Components
- `src/lib/ui/blocks/AuthCard.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/auth` sign-in parts, replaced by `AuthCard`.
- New in `$lib/ui`: `AuthCard` already in `$lib/ui`.
- Route-local: none.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
