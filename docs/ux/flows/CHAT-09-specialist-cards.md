# CHAT-09 — See specialist results as clear cards

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `reminders.rs`, `money.rs`, `connections.rs`, `project_activity.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-09-specialist-cards.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat-rich.e2e.ts`

## User story
As a builder working with Dana (finance), Kala (reminders), Tara (Google Workspace), Raga (training) and Iris (data), I want their results as compact cards, so that I can act without reading paragraphs.

## Acceptance
- Every specialist block (`card`, `answer`, `decision`, `questions`, `form`, `selection`, `cart`, `reminder`, `memory`, `connect`, `handoff`, checklist, `stepper`, `timeline`, `task`) renders as a unified v4 card with clear visual hierarchy.
- Money uses tabular numbers (`Rp 450.000`) in centered inset highlight strips; status badges sit top-right; footers stay right-grouped on desktop and full-width/50-50 44px on mobile.
- Live actions connect directly to the backend: `POST /reminders/:id` (`done`/`snooze`), `DELETE /memory/:id` (`Undo`), OAuth connect links, and answer/form submission messages.

## Happy path
1. Crew responds with any specialist schema (e.g., Dana's saved expense `DataViewCard kind="card"`, Kala's `CrewActionCard kind="reminder"`, Tara's `CrewActionCard kind="connect"`, or an `InteractiveFormCard`).
2. Inspect key figures and metadata immediately without scanning walls of text.
3. Click the primary action (`Done`, `Remind later`, `Connect Google`, `Undo`, `Send answers`, `Save details`) to complete the action directly in-thread.

## States
| State | Behaviour |
|---|---|
| **Empty** | Specialist cards omit optional subtitle/detail/footer rows cleanly when data is absent so zero hollow rows appear. |
| **Loading** | Task progress cards (`ProgressBlock kind="task"`) display live progress bars and ETA while work runs; reminder/approval buttons show busy state while submitting. |
| **Error** | Failed reminder/memory actions show a plain human error toast; already-removed reminders gracefully show a resolved state. |
| **Populated** | All 11 v4 `$lib/ui/blocks/` specialist cards rendered live via `ReplyBlocks.svelte` with `@container (max-width: 440px)` adaptation. |
| **Mobile** | Single-column layout, aligned mobile receipt rows, full-width/50-50 44px action buttons, and zero clipped text at `390px` and `320px`. |

## Viewports
- Desktop 1280×800: crisp single-row reminder/connect/memory cards, 2-column forms, and right-grouped footers inside the 720px thread.
- Tablet 820×1180: full-width cards inside the thread column.
- Mobile 390×844 and 320 reflow: container-query adaptive single-column forms, stacked comparison cards, and 44px touch footers.

## Components
- `src/lib/ui/blocks/DataViewCard.svelte`
- `src/lib/ui/blocks/ChartCard.svelte`
- `src/lib/ui/blocks/ProgressBlock.svelte`
- `src/lib/ui/blocks/ClarifyCard.svelte`
- `src/lib/ui/blocks/InteractiveFormCard.svelte`
- `src/lib/ui/blocks/CrewActionCard.svelte`
- `src/lib/ui/blocks/ApprovalCard.svelte`

## Design system decisions
- Ported from `$lib/ds`: replaced all legacy `$lib/ds/blocks/*` renderers in `ReplyBlocks.svelte` with the 11 unified v4 `$lib/ui/blocks/` components.
- New in `$lib/ui`: `DataViewCard.svelte`, `ChartCard.svelte`, `ProgressBlock.svelte`, `ClarifyCard.svelte`, `InteractiveFormCard.svelte`, `CrewActionCard.svelte`, `ApprovalCard.svelte`.
- Route-local: `src/lib/chat/ReplyBlocks.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
