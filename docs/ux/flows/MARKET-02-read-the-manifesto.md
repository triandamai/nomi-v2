# MARKET-02 — Read the manifesto as a book

- **Status:** `building`
- **Domain:** MARKET
- **Routes:** `/(public)/manifesto`
- **Backend:** `routes/waitlist.rs` (page events)
- **Preview:** `/manifesto`
- **Flow:** `docs/ux/flows/MARKET-02-read-the-manifesto.flow.json`
- **PR:** #523
- **E2E:** `frontend-new/e2e/waitlist.e2e.ts`

## User story
As someone deciding whether to trust Nomi, I want to read why Trian is building it, in his own voice, so that I understand what Nomi stands for before I join the waitlist.

## Acceptance
- The manifesto is a paper book: closed cover first, then pages turned by swipe, drag, click, arrow keys or the page buttons.
- A page turn bends like paper from the corner you grab and can be reversed mid-turn; a flick turns the page.
- The counter always says where you are ("Page 2 of 10" on a phone, "Pages 3–4 of 10" on desktop).
- The last page is the waitlist form; it cannot take focus until the reader reaches it.
- All text is real HTML, readable by screen readers and search engines in reading order.
- Reduced motion turns pages with a fade instead of a curl.

## Happy path
1. Reader opens `/manifesto` and sees the closed book on the aura desk.
2. They press "Open the manifesto" or swipe; the cover turns.
3. They read page by page; on a phone the left page runs off the screen with a soft centre crease.
4. On the last spread the waitlist card slides up out of its pocket; they join from there.

## States
| State | Behaviour |
|---|---|
| **Empty** | Closed book with the cover and the "Open the manifesto" button; the turn hint is hidden. |
| **Loading** | Server-rendered text; the book arrives once with a short entrance, nothing waits on data. |
| **Error** | Joining from the last page shows the WaitlistForm error and offline messages in place. |
| **Populated** | Open book with the page counter, previous and next buttons, and the swipe hint until the first turn. |
| **Mobile** | One page at a time with the centre crease on the left; swipe turns with a 2D paper curl; 320 fits without horizontal scroll. |

## Viewports
- Desktop 1280×800: two-page spread, cover opens to the right, corner curl follows the pointer.
- Tablet 820×1180: single page with the centre crease.
- Mobile 390×844 and 320 reflow: single page, page width follows the screen, controls below the book.

## Components
- `frontend-new/src/lib/ui/shells/PublicShell.svelte`
- `frontend-new/src/lib/ui/blocks/WaitlistForm.svelte`
- Route-local: `manifesto/_components/Book.svelte`; curl geometry in `src/lib/waitlist/book.ts`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none beyond MARKET-01's shell and form.
- Route-local: the book; nothing else in the product turns pages.

## Verification
- [x] Desktop, tablet and mobile in dark and light
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
