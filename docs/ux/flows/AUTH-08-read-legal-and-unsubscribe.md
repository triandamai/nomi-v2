# AUTH-08 — Read a legal document or unsubscribe without signing in

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/legal`, `/legal/[doc]`, `/legal/[doc]/v/[version]`, `/unsubscribe/[token]`
- **Backend:** `legal.rs`, `notifications.rs`
- **Preview:** `/legal`
- **Flow:** `docs/ux/flows/AUTH-08-read-legal-and-unsubscribe.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a user or visitor, I want to read any version of the legal documents and unsubscribe from email in one click, so that I stay in control without an account.

## Acceptance
- Each document shows its version, effective date and a list of older versions.
- Documents read well on a phone: headings, anchors, no horizontal scroll.
- Unsubscribe works without signing in and confirms which emails stop.

## Happy path
1. Open `/legal` while logged out to browse published policies (Terms of Service, Privacy Policy under UU PDP, Acceptable Use) in Bahasa Indonesia or English.
2. Open `/legal/[doc]` or a historical archive `/legal/[doc]/v/[version]` to read the full text, effective date, plain-language summary, and downloadable PDF link.
3. Or open `/unsubscribe/[token]` directly from an email footer and click once (`POST /api/email/unsubscribe`) to stop non-essential emails without signing in.

## States
| State | Behaviour |
|---|---|
| **Empty** | If no prior versions exist for a document, the version history list notes that the current version is the initial release. |
| **Loading** | Server-rendered document body loads immediately; unsubscribe button shows busy feedback while confirming token revocation. |
| **Error** | Invalid or expired unsubscribe link or missing version renders a calm `StateBanner` explaining how to manage preferences in Settings or contact privacy support, with zero raw status codes. |
| **Populated** | Clean 68ch editorial typography with version badge, effective date, language toggle (`ID` / `EN`), version switcher, and confirmed unsubscribe receipt stating transactional security codes still arrive when requested. |
| **Mobile** | 390px single-column prose with sticky document header, collapsible version picker, and full-width 44px unsubscribe confirmation button. |

## Viewports
- Desktop 1280×800: `PublicShell` with left table-of-contents / version rail and 68ch reading column.
- Tablet 820×1180: top version bar above centered reading column.
- Mobile 390×844 and 320 reflow: single-column reading view with zero horizontal scroll on tables or clauses.

## Components
- `src/lib/ui/shells/PublicShell.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: public legal reader standardized on `PublicShell`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/legal/+page.svelte` and `src/routes/unsubscribe/[token]/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
