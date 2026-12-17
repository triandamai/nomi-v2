# CHAT-03 — Read text replies clearly: prose, code, tables and sources

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `sessions.rs`, `message_steps.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-03-text-responses.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat-rich.e2e.ts`

## User story
As a builder, I want every text reply (markdown, code and diffs, tables, citations) to read well on desktop and a 390px phone, so that I can use the answer straight away.

## Acceptance
- Markdown headings, lists and links render with the 5-step v4 type scale (`ChatProse`) and tabular numbers; live token counts surface subtly in the reply meta line when `show_reply_tokens` is enabled.
- Code blocks (`CodeDiffCard kind="code"`, `HighlightedReply`) have copy and language; diffs (`kind="diff"`) show added and removed lines with stats.
- Wide tables (`DataViewCard kind="table"`) scroll inside their card, never the page; comparison tables stack cleanly into option cards on mobile.
- Charts (`ChartCard`) render bar, line, and donut data natively; sources (`MediaBlock kind="sources"`) expand and jump directly to the cited PDF page in `FileViewer`.

## Happy path
1. Crew sends a reply containing markdown plus structured blocks (`table`, `comparison`, `list`, `answer`, `chart`, `code`, `diff`, `sources`).
2. `ReplyBlocks.svelte` maps every schema from `src/lib/adapters/blocks.ts` to its matching `$lib/ui/blocks/` card with a subtle `180ms` entrance.
3. Click Copy on code blocks (icon morphs to checkmark), inspect chart values, or click a source citation to open the attached PDF at the cited page.

## States
| State | Behaviour |
|---|---|
| **Empty** | Empty table/list/source blocks are omitted cleanly rather than rendering hollow chrome. |
| **Loading** | Prose streams smoothly; structured cards enter via `@starting-style` once their block payload arrives. |
| **Error** | Unknown future view kinds render a calm informational fallback note without breaking surrounding blocks. |
| **Populated** | Prose + `DataViewCard` (table, comparison, list, answer), `ChartCard` (bar/line/donut), `CodeDiffCard` (code/diff), and `MediaBlock` (sources). |
| **Mobile** | Tables scroll horizontally inside their card border, comparison views convert to stacked option cards at `<= 440px`, and source chips wrap cleanly at `320px`. |

## Viewports
- Desktop 1280×800: crisp tabular tables, side-by-side comparison matrix with sticky corner header, full charts, and syntax-ready code cards.
- Tablet 820×1180: full-width cards inside the thread column with internal table scroll.
- Mobile 390×844 and 320 reflow: stacked comparison cards, horizontal inner-card table scroll, 44px touch targets.

## Components
- `src/lib/ui/blocks/DataViewCard.svelte`
- `src/lib/ui/blocks/ChartCard.svelte`
- `src/lib/ui/blocks/CodeDiffCard.svelte`
- `src/lib/ui/blocks/MediaBlock.svelte`

## Design system decisions
- Ported from `$lib/ds`: replaced legacy `TableBlock`, `ComparisonBlock`, `CodeBlock`, `DiffBlock`, `SourcesBlock`, and unsupported-chart fallback with unified v4 `$lib/ui/blocks/`.
- New in `$lib/ui`: `DataViewCard.svelte`, `ChartCard.svelte`, `CodeDiffCard.svelte`, `MediaBlock.svelte`.
- Route-local: `src/lib/chat/ReplyBlocks.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
