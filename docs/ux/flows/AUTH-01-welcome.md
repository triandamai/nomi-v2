# AUTH-01 — Understand Nomi before signing up

- **Status:** `proposed`
- **Domain:** AUTH
- **Routes:** `/welcome`
- **Backend:** `site_visits.rs`, `showcase.rs`
- **Preview:** `/welcome`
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
1. Open `/welcome` (`nomi.build` when beta is open): inspect the live prompt composer, crew roster strip (Nomi, Rena, Sora, Koda, Dana, Iris), and UMKM showcase apps with Rp pricing.
2. Type a starter prompt or click an example chip; no LLM turn runs yet while logged out, and submitting stashes `?q=` into `/register` or `/sign-in?redirect_to=/chat/new?q=…`.
3. Complete sign-up (`AUTH-02`) and first-run (`AUTH-06`); Nomi immediately opens the stashed prompt on Turn 1.

## States
| State | Behaviour |
|---|---|
| **Empty** | Showcase fallback renders curated Indonesian UMKM examples (Warung Kopi POS, Invoice Studio ID, Antrean Klinik) if the dynamic showcase list is empty. |
| **Loading** | Instant SSR landing shell with skeleton shimmer on showcase previews only if thumbnails are still streaming. |
| **Error** | If prompt handoff or showcase fetch fails, a calm `StateBanner` keeps the typed prompt in the composer and offers direct Sign up / Try demo (`/play`) links without raw HTTP codes. |
| **Populated** | Full marketing stage with interactive `PromptComposer`, crew capability cards, code-ownership guarantee ("Export full `.zip` or push to GitHub anytime"), Rp plan comparison, and Sign in / Try it free CTAs. |
| **Mobile** | Single-column 390px editorial stack with sticky top header (`Sign in` + `Try free` >= 44px touch targets), 16px prompt input text, and horizontal snap-scroll showcase cards. |

## Viewports
- Desktop 1280×800: `PublicShell` editorial hero with centered prompt stage, 3-column showcase grid, crew showcase, and Rp pricing table.
- Tablet 820×1180: 2-column showcase grid and full-width prompt composer.
- Mobile 390×844 and 320 reflow: single-column stack with thumb-sized 44px CTAs and zero horizontal overflow.

## Components
- `src/lib/ui/shells/PublicShell.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/StarterChips.svelte`
- `src/lib/ui/blocks/CommunityCard.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: public landing hero and showcase tiles unified on `$lib/ui` tokens.
- New in `$lib/ui`: `PublicShell` and `CommunityCard`.
- Route-local: `src/routes/welcome/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Real screenshots captured via `npm run flows:snap` and verified in `/flows`
- [ ] Production route on `$lib/ui` with a Playwright e2e
