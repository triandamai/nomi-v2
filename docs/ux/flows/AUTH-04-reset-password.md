# AUTH-04 — Reset a forgotten password

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/forgot-password`, `/(auth)/reset-password`
- **Backend:** `auth.rs`
- **Preview:** `/redesign?view=auth`
- **Flow:** `docs/ux/flows/AUTH-04-reset-password.flow.json`
- **PR:** none yet
- **E2E:** `frontend-new/e2e/backend/auth.e2e.ts`

## User story
As a builder locked out of my password, I want a reset link by email, so that I get back in without losing work.

## Acceptance
- "Kirim tautan" sends a one-hour, single-use link and never says whether the email has an account.
- The new password needs 8 characters or more, typed twice; saving signs every other device out.
- An expired or used link says so and offers "Kirim tautan baru".

## Happy path
1. From password sign-in, open "Lupa kata sandi?" and enter the email.
2. "Kalau ada akun untuk {email}, tautan … sedang dikirim." with "Pakai email lain".
3. Open the link, choose and repeat the new password, "Simpan kata sandi baru", then sign in.

## States
| State | Behaviour |
|---|---|
| **Empty** | Email field and "Kirim tautan"; on reset, the two password fields with the 8-character helper. |
| **Loading** | The submit button is busy while the link is sent or the password saved. |
| **Error** | "Gagal mengirim tautan. Coba lagi.", "Gagal menyimpan kata sandi baru. Coba lagi.", mismatched passwords under the field, and "Tautan ini sudah kedaluwarsa" with "Kirim tautan baru". |
| **Populated** | The sent confirmation names the email with "Pakai email lain". |
| **Mobile** | Flush sheet, full-width buttons, 16px fields. |

## Viewports
- Desktop 1280×800: two sheets on the rail ground. The leading sheet sits on the aura with Nomi, the value line, the two checks and the crew; the main sheet holds the step in a 380px start-aligned column.
- Tablet 820×1180: the main sheet alone; the value line and checks sit above the step.
- Mobile 390×844 and 320 reflow: the sheet goes flush to the screen edges, the checks hide, buttons are 44px tall on touch and fields use 16px text.

## Components
- `src/lib/ui/shells/AuthShell.svelte`
- `src/lib/ui/blocks/AuthStep.svelte`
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
