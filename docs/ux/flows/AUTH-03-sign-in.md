# AUTH-03 — Sign in and pick up where I left off

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/sign-in`
- **Backend:** `auth.rs`, `google_auth.rs`, `email_code.rs`
- **Preview:** `/redesign?view=auth`
- **Flow:** `docs/ux/flows/AUTH-03-sign-in.flow.json`
- **PR:** none yet
- **E2E:** `frontend-new/e2e/backend/auth.e2e.ts`

## User story
As a returning builder, I want to sign in with Google or an email code, so that I can resume my chats and apps.

## Acceptance
- Google or an email code both land on the page that asked for sign-in, or Home.
- The method used last time comes first, with "Terakhir kamu masuk dengan Google" (or email) under it.
- Wrong password, too many codes, rate limits and going offline each have their own plain message.
- Signing in with a password stays available as its own mode for accounts that have one.

## Happy path
1. Open `/sign-in`: "Masuk atau buat akun", Google first, then email.
2. Continue with Google, or with email and the 6-digit code (AUTH-02 verify step).
3. Land on Home (HOME-01) or the page that asked for sign-in.

## States
| State | Behaviour |
|---|---|
| **Empty** | "Masuk atau buat akun" with Google, the "atau" divider and the email field. |
| **Loading** | "Mengirim kode…" on the email button, "Sedang masuk…" in password mode; the Nomi mark turns to thinking. |
| **Error** | Plain human messages only (never raw HTTP status or internal error codes): "Kata sandinya belum cocok. Coba lagi, atau masuk dengan kode lewat email.", "Terlalu banyak percobaan. Tunggu sebentar, lalu coba lagi.", the too-many-codes and offline messages in a StateBanner. If Google cannot be reached it stays visible and errors on use. |
| **Populated** | Last-used method first with its note; the email is kept after an error. |
| **Mobile** | Full-bleed aura stage with a single heading (no duplicate brand headline), crew strip hidden, no app tab bar before sign-in. |

## Viewports
- Desktop 1280×800: full-bleed editorial aura stage (`AuthShell` `layout="editorial"`) with top-left Nomi mark, centered 380px borderless form column, and quiet crew pill strip above the legal footer.
- Tablet 820×1180: same single-heading centered column on the aura stage.
- Mobile 390×844 and 320 reflow: single heading, crew strip hidden, 44px touch buttons and 16px input text.

## Components
- `src/lib/ui/shells/AuthShell.svelte`
- `src/lib/ui/blocks/AuthCard.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/auth/AuthLayout` and `ErrorCallout`, replaced by `AuthShell` and `AuthStep`.
- New in `$lib/ui`: `AuthShell` (shell), `AuthStep` (block); `AuthCard`, `OtpInput`, `Button` (`loading`, `href`) and `Input` (`helper`, `required`) upgraded.
- Route-local: none.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
