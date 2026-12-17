# AUTH-01 — Understand Nomi before signing up

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/welcome`
- **Backend:** `site_visits.rs`, `showcase.rs`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/AUTH-01-welcome.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a visitor who heard about Nomi, I want to see what it builds and try a prompt, so that I can decide whether to sign up.

## Acceptance
- The page shows real apps built with Nomi (UMKM, freelancer, student examples) with prices in Rp.
- A visitor can type a first prompt; signing up keeps that prompt for the first chat.
- Sign up and sign in are one tap away on desktop and phone.
- Export and ownership ("your code is yours") are stated on the page, not hidden in FAQs.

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
