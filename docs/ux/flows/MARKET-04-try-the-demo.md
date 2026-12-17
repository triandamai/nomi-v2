# MARKET-04 — Build an app in the no-login demo

- **Status:** `building`
- **Domain:** MARKET
- **Routes:** `/(play)/play`
- **Backend:** `routes/playground.rs`, `nomi-usage/src/playground.rs`, `bootstrap/providers.rs`, `nomi-worker/src/account_erasure.rs`
- **Preview:** `/play`
- **Flow:** `docs/ux/flows/MARKET-04-try-the-demo.flow.json`
- **PR:** #528 (backend #527)
- **E2E:** none yet

## User story
As a UMKM owner or small team who hasn't signed up, I want to ask the Nomi crew for one app and publish it to a live link without creating an account, so that I can see what Nomi does for my business before launch on 7 Feb 2027.

## Acceptance
- `/play` opens without an account. Nothing is created until the visitor sends their first ask.
- The first send creates a demo visit (cookie session), one project and its chat in one step, then shows the build.
- The crew runs on the demo's DeepSeek model only; the composer shows the mode and model as locked.
- The page shows what is left of the shared demo budget (10.000.000 tokens) before starting, and the visitor's own allowance while building.
- The visitor sees what the crew is doing, with the real tool and target, and the preview reloads when files change.
- Publish turns the project into a live link the visitor can open and copy.
- When the shared budget or the visitor's allowance runs out, the crew stops with a plain note; the project stays open and publishable, and the waitlist form is right there.
- Demo projects, their chats and live links are deleted after the configured days (7 by default), and the page says so.
- A signed-in member who opens `/play` goes to a new chat; a demo visitor who opens any app page comes back to `/play`.

## Happy path
1. Visitor opens `/play`: the /redesign Home with "What are we building?", a composer locked to App on DeepSeek V4 Flash, three starters (Kasir warung kopi, Rekap stok gudang, Booking servis motor) and "10M of 10M demo tokens left".
2. They pick "Kasir warung kopi" and press "Build app".
3. The /redesign Build workspace opens: Koda's reply with its real tool steps ("write_files index.html") on the left, the live preview on the right, their own allowance above the composer.
4. They ask "Tambahin menu Es teh Rp 8.000" and watch the preview reload.
5. They press Publish, confirm "Publish live", and the live link is copied from the share button.

## States
| State | Behaviour |
|---|---|
| **Empty** | /redesign Home with the demo quota and deletion rule; the Build preview says it shows up once the crew writes the first page. |
| **Loading** | Composer rim runs and the send buttons wait; the crew's live tool steps show in the thinking timeline. |
| **Error** | Banner above the composer: offline, rate limited per network, failed to start, message not sent, publish failed with the backend's reason, live feed dropped. Demo off, demo full and server unreachable replace the composer with the banner and the waitlist link. |
| **Populated** | Real chat, preview iframe with reload and open-in-tab, Publish dialog, share button once live. |
| **Mobile** | The /redesign mobile build bar: Chat and Preview tabs, Publish in the top bar. |

## Viewports
- Desktop 1280×800: /redesign shell with the spine (Home, theme), chat beside the preview.
- Tablet 820×1180: /redesign build bar with Chat and Preview tabs.
- Mobile 390×844 and 320 reflow: same, no horizontal scroll.

## Components
- `frontend-new/src/routes/redesign/components/AppShellV4.svelte`, `views/HomeView.svelte`, `views/BuildWorkspaceView.svelte`, driven by `(play)/play/playStore.svelte.ts` (a `NomiRedesignStore` holding the real project, chat, quota and publish state).
- `frontend-new/src/lib/ui/blocks/StateBanner.svelte` for the demo notices.

## Design system decisions
- Ported from `$lib/ds`: none; `Prose` renders the crew's replies.
- New in `$lib/ui`: none.
- /redesign views read an optional `store.demo` to hide prototype-only controls (workspaces, search, apps, Code, Design, ops tools, console, export) and show the real preview.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
