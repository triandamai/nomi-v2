# AUTH-08 — Read a legal document or unsubscribe without signing in

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/legal`, `/legal/[doc]`, `/legal/[doc]/v/[version]`, `/unsubscribe/[token]`
- **Backend:** `legal.rs`, `notifications.rs`
- **Preview:** none yet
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
