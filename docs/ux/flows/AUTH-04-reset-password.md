# AUTH-04 — Reset a forgotten password

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/forgot-password`, `/(auth)/reset-password`
- **Backend:** `auth.rs`
- **Preview:** `/redesign?view=auth`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder locked out of my account, I want to reset my password with an email code, so that I get back in without losing work.

## Acceptance
- Asking for a reset never reveals whether the email has an account.
- The code step accepts paste and explains an expired code with a way to send a new one.
- After the new password is set the user is signed in and sees a confirmation.

## Happy path
1. From sign-in choose "Forgot password?".
2. Enter the email and "Send code".
3. Enter the 6-digit code.
4. Set a new password and land on Home.

## States
| State | Behaviour |
|---|---|
| **Empty** | Email field, then a blank 6-box code input. |
| **Loading** | Not designed yet: sending and verifying states. |
| **Error** | Not designed yet: wrong code, expired code, too many attempts. The preview accepts any 6 digits. |
| **Populated** | Email carried over from sign-in. |
| **Mobile** | Same card; numeric keypad for the code. |

## Viewports
- Desktop 1280×800: centred card.
- Tablet 820×1180: centred card.
- Mobile 390×844 and 320 reflow: full-width card, code boxes shrink to fit 320.

## Components
- `src/lib/ui/blocks/AuthCard.svelte`
- `src/lib/ui/blocks/OtpInput.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/auth` reset parts.
- New in `$lib/ui`: none.
- Route-local: new-password form.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
