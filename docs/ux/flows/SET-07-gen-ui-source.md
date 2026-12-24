# SET-07 — Choose a Generative UI source

- **Status:** `proposed`
- **Domain:** SET
- **Routes:** `/(app)/settings/gen-ui`
- **Backend:** `GET/POST /api/gen-ui-sources`, `GET/PUT/DELETE /api/gen-ui-sources/:id`, `POST /api/gen-ui-sources/:id/refresh`, `PUT /api/gen-ui-sources/selected`
- **Preview:** `/settings/gen-ui`
- **Flow:** `docs/ux/flows/SET-07-gen-ui-source.flow.json`
- **PR:** #681 (backend #680)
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
| **Empty** | Nomi’s own components, in use. |
| **Loading** | The save button is busy while a link is read. |
| **Error** | The field says what’s wrong with the link; the last good copy is kept. |
| **Populated** | Nomi’s own plus a saved source, one in use. |
| **Mobile** | The same rows on their own screen. |

## Viewports
- Desktop 1280×800: a large popup over the page the person was on, sections on the left.
- Tablet 820×1180: the same popup, narrower.
- Mobile 390×844 and 320 reflow: each section is its own screen with a way back.

## Components
- `src/routes/(app)/SettingsPopup.svelte`
- `src/lib/ui/blocks/SettingsScreen.svelte`
- `src/lib/ui/blocks/SettingsGroup.svelte`
- `src/lib/ui/blocks/SettingRow.svelte`
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Textarea.svelte`
- `src/lib/ui/blocks/ConfirmDialog.svelte`

## Design system decisions
- Ported from `$lib/ds`: none.
- New in `$lib/ui`: none.
- Route-local: `settings/gen-ui/+page.svelte`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
