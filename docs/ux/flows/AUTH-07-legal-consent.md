# AUTH-07 — Agree to the terms knowingly, and again when they change

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/(auth)/register`, `/(app)/settings/legal`
- **Backend:** `legal.rs`, `account.rs`
- **Preview:** `/settings/legal`
- **Flow:** `docs/ux/flows/AUTH-07-legal-consent.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As an Indonesian user, I want to see exactly what I agree to (Terms, Privacy under UU PDP, age 18+) and be asked again when a policy changes, so that my consent means something.

## Acceptance
- Sign-up asks for Terms, Privacy and 18+ in plain words, each linking to the exact version.
- When a new policy version is published, signed-in users meet a consent gate with a short "what changed" summary before continuing.
- Declining explains the consequence and offers export and account deletion (SET-06), never a trap.
- Settings → Legal shows which version I accepted and when.

## Happy path
1. During `/register` or `/first-run?step=consent` (or the re-consent gate when `GET /api/legal/status` reports `outdated: true`), review plain-language summaries of Terms, UU PDP Privacy Policy, and 18+ confirmation with direct version links.
2. Tick explicit consent checkboxes and confirm (`POST /api/legal/accept`); no crew agent runs until consent is recorded.
3. Visit `/settings/legal` anytime to verify accepted document versions, effective dates, acceptance timestamps, or trigger a full UU PDP data export (`SET-06`).

## States
| State | Behaviour |
|---|---|
| **Empty** | New account before acceptance sees unchecked Terms, Privacy, and 18+ boxes with "What you're agreeing to" plain-language bullets. |
| **Loading** | Submit button shows busy loading state while `POST /api/legal/accept` records versioned timestamps. |
| **Error** | Plain-language `StateBanner` if saving consent fails, preserving checked boxes; declining opens a clear portability panel offering `nomi-data.zip` export and account deletion. |
| **Populated** | `/settings/legal` displays accepted versions (e.g. `2026-01`), exact acceptance timestamps, links to historical versions, and UU PDP data portability controls. |
| **Mobile** | Full-width 44px checkbox rows and stacked action footer on 390px and 320px viewports with readable 14.5px legal summaries. |

## Viewports
- Desktop 1280×800: `AuthShell` during registration/re-consent and `SettingsShell` (`820px` column) in `/settings/legal`.
- Tablet 820×1180: padded single-column reading layout.
- Mobile 390×844 and 320 reflow: single-column cards with full-width primary action buttons.

## Components
- `src/lib/ui/shells/AuthShell.svelte`
- `src/lib/ui/blocks/SettingsShell.svelte`
- `src/lib/ui/primitives/Checkbox.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: legal acceptance rows moved to `$lib/ui` `Checkbox` and `Card`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/settings/legal/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
