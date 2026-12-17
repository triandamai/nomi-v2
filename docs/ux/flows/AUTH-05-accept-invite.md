# AUTH-05 — Join a workspace from an invite

- **Status:** `designed`
- **Domain:** AUTH
- **Routes:** `/(auth)/invite/[code]`
- **Backend:** `orgs.rs`, `auth.rs`
- **Preview:** `/redesign?view=auth`
- **Flow:** `docs/ux/flows/AUTH-05-accept-invite.flow.json`
- **PR:** none yet
- **E2E:** `frontend-new/e2e/backend/auth.e2e.ts`

## User story
As an invited teammate, I want to open an invite link and land in the shared workspace, so that I can start working with the team.

## Acceptance
- Signed out, the invite offers "Buat akun" and "Aku sudah punya akun", and opens itself after sign-in.
- Signed in, it names who invited me, to which workspace or project, and what I can do there.
- Expired, used, wrong-account, already-a-member and missing invites each explain what happened and the next step.

## Happy path
1. Open the invite link.
2. Sign in or create an account if needed (AUTH-02, AUTH-03); the invite returns.
3. "Gabung ke {org}" (or "Gabung dan buka {project}") opens the workspace.

## States
| State | Behaviour |
|---|---|
| **Empty** | Signed out: "Kamu diundang ke Nomi" with "Buat akun" and "Aku sudah punya akun". |
| **Loading** | The join button is busy while the invite is accepted. |
| **Error** | "Undangan ini sudah kedaluwarsa", "sudah dipakai", "untuk email lain" with "Masuk dengan akun lain", "tidak ditemukan", and "Gagal menerima undangan. Coba lagi." |
| **Populated** | "{inviter} mengundangmu ke {org} sebagai {role}." with "Gabung ke {org}" and "Nanti saja"; project invites add what access I get. |
| **Mobile** | Flush sheet, buttons full width and stacked. |

## Viewports
- Desktop 1280×800: two sheets on the rail ground. The leading sheet sits on the aura with Nomi, the value line, the two checks and the crew; the main sheet holds the step in a 380px start-aligned column.
- Tablet 820×1180: the main sheet alone; the value line and checks sit above the step.
- Mobile 390×844 and 320 reflow: the sheet goes flush to the screen edges, the checks hide, buttons are 44px tall on touch and fields use 16px text.

## Components
- `src/lib/ui/shells/AuthShell.svelte`
- `src/lib/ui/blocks/AuthStep.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/auth/AuthLayout` and `ErrorCallout`, replaced by `AuthShell` and `AuthStep`.
- New in `$lib/ui`: `AuthShell` (shell), `AuthStep` (block); `AuthCard`, `OtpInput`, `Button` (`loading`, `href`) and `Input` (`helper`, `required`) upgraded.
- Route-local: none.

## Verification
- [x] Desktop, tablet and mobile in dark and light in the preview
- [x] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
