# SET-07 — Choose a Generative UI source

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/gen-ui`
- **Backend:** `GET/POST /api/gen-ui-sources`, `GET/PUT/DELETE /api/gen-ui-sources/:id`, `POST /api/gen-ui-sources/:id/refresh`, `PUT /api/gen-ui-sources/selected`
- **Preview:** none yet
- **Flow:** `docs/ux/flows/SET-07-gen-ui-source.flow.json`
- **PR:** none yet
- **E2E:** none yet

## User story
As a Nomi user, I want to add and select a Generative UI source (a pasted markdown component catalog, a documentation URL, or an `llms.txt` link) in Settings, so that every crew member participating in a turn builds and describes UI using my preferred component library and tokens.

## Acceptance
- Users can open Settings › Gen UI source on desktop, tablet, and mobile.
- Users can add a source as a Markdown catalog (pasted directly, up to 64 KB), a URL, or an `llms.txt` link (fetched and cached on save, with SSRF protection against private addresses).
- Users can switch the active source between any saved source or Nomi default; at most one source is active per account.
- Users can refresh a URL or `llms.txt` source on demand to update its cached catalog, edit a source's name/content/URL, or remove a source.
- The active source's cached catalog is injected into the system prompt of every agent participating in a turn and support replies (`/api/support/v1/ask`).
- Support replies in `/admin/support` and support-sourced chats in `/chat/[id]` render fenced code/UI blocks inside the highlighted `CodeBlock` bubble (language header, line numbers, syntax highlight, copy) when Gen UI is enabled.

## Happy path
Open Settings › Gen UI source, click Add source, choose Markdown catalog / URL / llms.txt, save (fetching and caching remote sources automatically), and confirm the new source is marked Active.

## States
| State | Behaviour |
|---|---|
| **Empty** | Nomi default is selected and an empty-state banner prompts adding the first custom Gen UI source. |
| **Loading** | Loading banner inside the Edit dialog while full cached content loads; busy button states during fetch/refresh/save. |
| **Error** | Inline field validation errors on submit, dismissible error banner for action failures, and 503 error page if the list fails to load. |
| **Populated** | Radio-selectable list showing Nomi default plus saved sources with kind badge, size, fetched/updated date, preview, and Refresh/Edit/Remove actions. |
| **Mobile** | Renders PhoneBackBar to You, stacks source actions and tips single-column, and uses bottom-sheet Dialogs. |

## Viewports
- Desktop 1280×800: centered 820px reading column inside Settings with 3-column source-type guide cards.
- Tablet 820×1180: full-width padded column with wrapping action rows.
- Mobile 390×844 and 320 reflow: single-column layout with PhoneBackBar and full-width bottom-sheet dialogs.

## Components
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Card.svelte`
- `src/lib/ui/primitives/Badge.svelte`
- `src/lib/ui/primitives/Input.svelte`
- `src/lib/ui/primitives/Textarea.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Checkbox.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/blocks/StateBanner.svelte`

## Design system decisions
- Ported from `$lib/ds`: none; uses existing `$lib/ui` primitives and blocks directly alongside shared `Icon.svelte`.
- New in `$lib/ui`: none.
- Route-local: `src/routes/(app)/settings/gen-ui/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
