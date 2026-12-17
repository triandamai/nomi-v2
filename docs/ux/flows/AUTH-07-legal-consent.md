# AUTH-07 — Agree to the terms knowingly, and again when they change

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/(auth)/register`, `/(app)/settings/legal`
- **Backend:** `legal.rs`, `account.rs`
- **Preview:** none yet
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
