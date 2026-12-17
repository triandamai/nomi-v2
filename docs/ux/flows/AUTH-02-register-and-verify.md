# AUTH-02 — Create an account and verify my email

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/register`, `/(auth)/verify`
- **Backend:** `auth.rs`, `google_auth.rs`, `email_code.rs`
- **Preview:** `/redesign?view=auth`
- **Flow:** `docs/ux/flows/AUTH-02-register-and-verify.flow.json`
- **PR:** none yet
- **E2E:** `frontend-new/e2e/backend/auth.e2e.ts`

## User story
As a new builder, I want to create an account with Google or a 6-digit email code, so that my account is mine and safe without another password.

## Acceptance
- Creating an account is Google or an email code only; no password is asked. A password can be set later in Settings.
- The code field takes paste and phone autofill (`one-time-code`), shows "Kirim ulang dalam 45 detik" as a timer, then "Kirim ulang kode".
- A wrong, expired or locked code each says what happened and what to do next, and "Ganti email" always leads back.
- Google sign-up skips the code and goes to first run (AUTH-06).

## Happy path
1. Open `/register` (or `/sign-in` for a new email): "Lanjutkan dengan Google" first, then the email field and "Lanjutkan dengan email".
2. The code goes out; `/verify` reads "Masukkan 6 digit kode yang kami kirim ke {email}."
3. Type or paste the 6 digits; the account is made and first run opens.

## States
| State | Behaviour |
|---|---|
| **Empty** | Email field with the example "cth. budi@warungkopi.id"; Google button above it. |
| **Loading** | The submit button shows "Mengirim kode…" and is busy; on verify, the field locks while the code is checked. |
| **Error** | Plain human messages only (never raw HTTP status or internal error codes): "Kodenya belum cocok. Sisa {left} kali coba.", "Kode ini sudah tidak berlaku. Mulai lagi untuk dapat kode baru.", the locked message, "Kamu sudah meminta terlalu banyak kode. Coba lagi sekitar 1 jam lagi." and "Koneksi terputus. Periksa internet kamu, lalu coba lagi." in a StateBanner with the next action. |
| **Populated** | Verify shows the masked email, full-width `secondary` resend timer button stacked above a full-width `ghost` "Ganti email" button, "Buka Gmail" for Gmail addresses, and the spam note. |
| **Mobile** | Full-bleed aura stage with a single heading (no duplicate brand headline); the six code boxes span the column down to 320px; full-width 44px buttons stack cleanly. |

## Viewports
- Desktop 1280×800: full-bleed editorial aura stage (`AuthShell` `layout="editorial"` on register, `layout="centered"` on verify) with a centered 380px borderless form column and quiet crew pill strip above the legal footer.
- Tablet 820×1180: same single-heading centered column on the aura stage.
- Mobile 390×844 and 320 reflow: single heading, crew strip hidden, 44px touch buttons and 16px input text.

## Components
- `src/lib/ui/shells/AuthShell.svelte`
- `src/lib/ui/blocks/AuthCard.svelte`
- `src/lib/ui/blocks/AuthStep.svelte`
- `src/lib/ui/blocks/OtpInput.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/auth/AuthLayout` and `ErrorCallout`, replaced by `AuthShell` and `AuthStep`.
- New in `$lib/ui`: `AuthShell` (shell), `AuthStep` (block); `AuthCard`, `OtpInput`, `Button` (`loading`, `href`) and `Input` (`helper`, `required`) upgraded.
- Route-local: none.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
