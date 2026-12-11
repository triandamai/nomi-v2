# AUTH-02 — Create an account and verify my email

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/(auth)/register`, `/(auth)/verify`
- **Backend:** `auth.rs`, `google_auth.rs`, `legal.rs`
- **Preview:** none yet
- **PR:** none yet
- **E2E:** none yet

## User story
As a new builder, I want to register with email or Google and confirm a 6-digit code, so that my account is mine and safe.

## Acceptance
- Email, password (8+ characters) and the consent from AUTH-07 are asked once, validated on submit.
- The 6-digit code accepts paste, shows a resend timer, and explains a wrong or expired code.
- Google sign-up skips the code and goes straight to first-run (AUTH-06).
- Too many attempts shows when the user can try again, never a dead end.

## Happy path
Not designed yet.

## States
| State | Behaviour |
|---|---|
| **Empty** | Not designed yet. |
| **Loading** | Not designed yet. |
| **Error** | Not designed yet. |
| **Populated** | Not designed yet. |
| **Mobile** | Not designed yet. |

## Viewports
- Desktop 1280×800: not designed yet.
- Tablet 820×1180: not designed yet.
- Mobile 390×844 and 320 reflow: not designed yet.

## Components
None yet.

## Design system decisions
- Ported from `$lib/ds`: none yet.
- New in `$lib/ui`: none yet.
- Route-local: none yet.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
