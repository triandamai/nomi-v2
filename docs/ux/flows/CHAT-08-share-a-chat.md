# CHAT-08 — Share a read-only chat link

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`, `/shared/[token]`
- **Backend:** `shares.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-08-share-a-chat.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat-share.e2e.ts`

## User story
As a builder, I want to share a read-only link to a chat and choose whether attached files are included, so that I can show work to a client safely.

## Acceptance
- Sharing (`ChatShareDialog`) states who can view the link (`Anyone with link` or `Signed-in people`), supports `Include files` (`files_open`, guarded off while `Hide amounts and names` is enabled), and lets the owner copy or turn off the link immediately from either the chat or the `/shared/[token]` owner banner (with view count).
- A revoked or expired link renders a clear recovery card on `/shared/[token]` without exposing raw HTTP status numbers; viewers can also flag abuse via the v4 `"Report this page"` dialog (`POST /api/shared/:token/report`).
- The shared page renders cleanly on desktop and mobile with `[data-nv-root]` v4 tokens, read-only badge, crew mascots, open or private file chips, and zero sign-in wall for public links.

## Happy path
1. Click Share in the `/(app)/chat/[id]` desktop header or mobile Chat options sheet.
2. Create or update visibility (`public` / `signed-in`) and copy the `/shared/[token]` link.
3. Open `/shared/[token]` in a signed-out browser; read the full thread cleanly with Nomi header, Read-only `Badge`, crew bylines, and formatted prose.
4. Turn off sharing from the Share dialog; revisiting `/shared/[token]` explains the link is no longer available and offers a link back to Nomi.

## States
| State | Behaviour |
|---|---|
| **Empty** | Shared link with no messages still displays the clean header, title, and footer attribution. |
| **Loading** | Instant SSR load of the shared snapshot with no client waterfall. |
| **Error** | Revoked/missing token renders a centered v4 card (`sh-card`) with plain human explanation and `Go to Nomi` button; sign-in-restricted links show a direct `Sign in` button. |
| **Populated** | Clean centered 720px read-only thread on `--nv-bg` with Nomi mascot header, `Read-only` badge, right-aligned user bubbles, crew replies, and subtle footer CTA. |
| **Mobile** | Full-bleed responsive header and comfortable 15px prose padding at `390px` and `320px` with zero horizontal overflow. |

## Viewports
- Desktop 1280×800: centered 720px reading column with sticky translucent top bar.
- Tablet 820×1180: same centered reading column with comfortable margins.
- Mobile 390×844 and 320 reflow: full-width fluid column, wrapped metadata, full-width recovery action buttons.

## Components
- `src/lib/ui/shells/PublicShell.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Dialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: `/shared/[token]/+page.svelte` migrated completely off legacy `$lib/ds/surfaces` and `$lib/ds/thread/` onto `PublicShell.svelte`, `[data-nv-root]` v4 tokens, `Badge`, `Button`, and pure v4 markdown/file rendering (zero legacy `$lib/ds/` component imports).
- New in `$lib/ui`: none (reuses `PublicShell`, `Badge`, and `Button`).
- Route-local: `src/routes/shared/[token]/+page.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
