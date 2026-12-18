# MARKET-01 — Join the waitlist before launch

- **Status:** `building`
- **Domain:** MARKET
- **Routes:** `/(public)/waitlist`, `/(public)/waitlist/joined`, `/(public)/waitlist/verify/[token]`
- **Backend:** `routes/waitlist.rs`, `waitlist.rs`, `routes/admin_waitlist.rs`, `nomi-worker/src/waitlist_mail.rs`
- **Preview:** `/waitlist`
- **Flow:** `docs/ux/flows/MARKET-01-join-the-waitlist.flow.json`
- **PR:** #523
- **E2E:** `frontend-new/e2e/waitlist.e2e.ts`

## User story
As a UMKM owner, small business or small company that wants its own app or internal tool, I want to join Nomi's waitlist in one step, so that I hear from the crew the day Nomi launches on 7 Feb 2027.

## Acceptance
- Signed-out visitors to `/`, `/welcome` and `/register` land on `/waitlist` while the public beta is closed.
- The page says what Nomi builds, for whom, and the launch date, before asking for anything.
- On environments with the launch video enabled (`PUBLIC_WAITLIST_VIDEO_URL` or `PUBLIC_WAITLIST_VIDEO_STAGE=1`), the launch video stage sits right after "How it works" in the second `AuraStage`, and the build workspace screenshot moves to the bottom right before the closing waitlist CTA email.
- The launch video uses a click-to-play poster facade so zero third-party requests, cookies, or browser storage entries are added on page load, and streams adaptive HLS (`.m3u8`) or byte-range chunks instead of downloading full video files.
- While waiting list mode is active (`beta === 'closed'`), all Sign-In links are hidden on the waitlist, manifesto, and legal site; signed-in non-staff beta users are strictly confined to `/beta-closed` (and project/account data export routes) with zero access to app pages or APIs.
- Terms (`/terms` → `/legal/ketentuan`) and Privacy (`/privacy` → `/legal/privasi`) share `PublicShell`, the updated Light/Dark Nomi logo lockup, and zero Sign-In links during waitlist mode.
- An accessible FAQ accordion (`#faq`) sits above the closing CTA and mirrors `FAQPage` JSON-LD structured data 1:1.
- The public header hides the "Try the demo" (`/play`) link by default until `PUBLIC_SHOW_DEMO=1` is enabled for the demo announcement.
- Joining needs only an email; business type and "what do you want to build" are optional.
- Joining twice with the same email gives the same calm confirmation and never reveals whether the address was already on the list.
- After joining, `/waitlist/joined` confirms the email, offers an .ics and Google Calendar link for launch day, and a way to fix a typo.
- Opening `/?ref=CODE` or `/waitlist?ref=CODE` resolves the inviter's public display name (with zero cookies or storage added on passive visits), shows an invite pill above the hero title, and attributes the signup once confirmed.
- Confirming email on `/waitlist/verify/[token]` opens the Nomi Crew Launch Quest & Top-10 Leaderboard Hub inside an `AuraStage` sheet: personal referral URL copy/share bar, inline display-name disclosure editor, 4-step Crew milestone track (`Confirmed → 1st invite → Top 10 · 2M+ → Top 3 · 10M+`), live next-rank coaching, Top-3 Crew Podium (`100M / 50M / 10M tokens`), and ranks `#4–#10` (`2M tokens` each, 174M total launch token pool).
- Admins manage the referral leaderboard, anti-abuse IP flags, disqualify/reinstate actions, winners CSV export (`/admin/waitlist/referrals`), and CEO sender waves (`Trian Damai <trian@nomi.build>`) in `/admin/waitlist/email`.
- When the list is closed, the form is replaced by a calm closed note; nothing is lost.
- Page views, CTA clicks and submits are counted without storing an IP or email in the event.

## Happy path
1. Visitor opens `/waitlist` and reads the hero: the app your business needs, built with the Nomi Crew, launching 7 Feb 2027.
2. They type `budi@warungkopi.id`, optionally pick "UMKM" and "Till and stock for 2 branches", and press "Join the waitlist".
3. They land on `/waitlist/joined`: a crew chat where Nomi, Kala, Koda, Rena, Sora and Dana each leave one short note (calendar, first app idea, manifesto, share link, privacy).
4. A welcome email arrives; every email carries a one-click unsubscribe.

## States
| State | Behaviour |
|---|---|
| **Empty** | Form idle with the email field focused on demand; the helper line says launch news only. When the video stage is enabled without a video URL yet, `LaunchVideoStage` shows a calm coming-soon title card with no dead play button. |
| **Loading** | Submit button reads "Joining…" and is disabled; the form keeps its height. Clicking play on the launch video locks the 16:9 frame and shows a calm loading state until media is ready. |
| **Error** | Inline alert under the form: not saved, try again; rate limit and offline get their own plain messages. The typed values stay. Video load or offline failures show a plain recovery card with Retry and optional external link (no raw error codes). |
| **Populated** | Redirect to `/waitlist/joined` with the crew notes; closed list shows the closed note instead of the form. When a launch video URL is configured, clicking play streams adaptive HLS `.m3u8` chunks (`hls.js` / native Safari HLS, `preload="none"`, `nodownload`) or byte-range media with captions, and the build screenshot sits above the closing CTA email. |
| **Mobile** | Single column, form full width, the product stages and 16:9 launch video stack cleanly with 44px touch targets; 320 reflows without horizontal scroll. |

## Viewports
- Desktop 1280×800: hero with the product stage beside it, sections one per screen, aura wash on every stage.
- Tablet 820×1180: hero stacks, product stage under the copy.
- Mobile 390×844 and 320 reflow: one column, full-width form and buttons, no horizontal scroll.

## Components
- `frontend-new/src/lib/ui/shells/PublicShell.svelte`
- `frontend-new/src/lib/ui/blocks/WaitlistForm.svelte`
- `frontend-new/src/lib/ui/primitives/Button.svelte`
- Route-local: `AuraStage`, `ProductStage`, `LaunchVideoStage`, `WaitlistFaq`, `CrewLineup`, `JoinForm`, `LaunchBadge` in `(public)/_components/`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: `PublicShell` (logo, Manifesto, language switch, footer) and `WaitlistForm` (idle, submitting, done, closed, error, offline).
- Route-local: the product stage and crew chat; they only make sense on the public pages.

## Verification
- [x] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
