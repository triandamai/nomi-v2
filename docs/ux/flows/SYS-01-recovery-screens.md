# SYS-01 — Recover from maintenance, errors and limits

- **Status:** `proposed`
- **Domain:** SYS
- **Routes:** `/maintenance`
- **Backend:** `maintenance.rs`
- **Preview:** `/maintenance`
- **Flow:** `docs/ux/flows/SYS-01-recovery-screens.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a user hitting maintenance, a 404 or 500, or a credit or rate limit, I want an honest screen with a clear next step, so that I am never stuck.

## Acceptance
- Maintenance shows when Nomi is expected back.
- Not found and server errors keep the shell and offer a way back.
- Limits say which limit, when it resets and how to raise it.

## Happy path
1. When scheduled maintenance is active (`GET /api/maintenance` returns `enabled: true`), requests route cleanly to `/maintenance` showing Nomi's calm status card, plain-language reason, and expected return time in the user's local timezone.
2. Click **Check again** to poll `/api/maintenance`; as soon as maintenance ends, `/maintenance` redirects straight back to the workspace.
3. On not-found or unexpected server errors (`+error.svelte`), the user sees plain human recovery copy (never raw HTTP numbers) with a one-tap return to Home.

## States
| State | Behaviour |
|---|---|
| **Empty** | When maintenance is off (`enabled: false`), visiting `/maintenance` redirects (`307`) immediately to `/` so users never linger on a stale status page. |
| **Loading** | **Check again** button enters loading spinner while re-checking live platform availability. |
| **Error** | If the status endpoint itself is unreachable during an outage, the screen stays calm and suggests retrying in a minute without exposing stack traces or `502`/`503` numbers. |
| **Populated** | Centered Nomi mascot, maintenance message, expected completion timestamp (e.g. `Back around 21:30 WIB`), and **Check again** action. |
| **Mobile** | Centered single-column recovery card at 390px and 320px with full-width 44px **Check again** CTA. |

## Viewports
- Desktop 1280×800: centered 440px recovery card on `PublicShell` aura background.
- Tablet 820×1180: same centered recovery card.
- Mobile 390×844 and 320 reflow: full-width padded recovery card with thumb-friendly button.

## Components
- `src/lib/ui/shells/PublicShell.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: maintenance and `+error.svelte` recovery cards use `$lib/ui` tokens and plain-language copy rules.
- New in `$lib/ui`: none.
- Route-local: `src/routes/maintenance/+page.svelte` and `src/routes/+error.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
