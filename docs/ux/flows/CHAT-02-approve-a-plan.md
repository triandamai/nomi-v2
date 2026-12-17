# CHAT-02 — Approve a plan before the crew runs it

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `plan_run.rs`, `approval_actions.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-02-approve-a-plan.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/plan-run.e2e.ts`

## User story
As a builder asking for a big task, I want Rena to show the plan (steps, scope, estimated cost) and wait for my go, so that nothing expensive runs by surprise.

## Acceptance
- The plan lists steps, which crew does each, and its current status badge before running.
- I can start the plan (`Start plan`), check first without side effects (`Check first`), or request changes inline (`Change plan`); nothing runs until I approve.
- Sensitive external tool actions render `ApprovalCard` with exact fields and Approve / Decline actions synced to `PUT /approval`.

## Happy path
1. Rena posts a plan block (`ContentBlock::Plan`) into the thread.
2. `PlanBlock` fetches the live plan versions from `/agent-plans/:sid` and renders `PlanRunCard` with steps, crew badges, and top-right status (`Ready to review` or `Updated plan`).
3. Click `Start plan` (`mode: 'run'`) or `Check first` (`mode: 'research'`) — calls `POST /agent-plans/:sid/run` and streams execution live.
4. Or click `Change plan` to reveal the inline change input and send revision instructions back to the thread.

## States
| State | Behaviour |
|---|---|
| **Empty** | Plan card stays hidden until the agent produces at least one step or status message. |
| **Loading** | Skeleton state while fetching `/agent-plans/:sid`, and spinner state on action buttons while submitting `POST /agent-plans/:sid/run`. |
| **Error** | Plain human `RunStateCard` (`kind="failed"`) when fetching or starting a plan fails, with Retry and zero raw status codes. |
| **Populated** | `PlanRunCard` showing numbered/checked steps, diff markers (`added`/`removed` for updated plans), crew tags, and right-grouped desktop footer (`Change plan`, `Check first`, `Start plan`). |
| **Mobile** | `@container (max-width: 440px)` stacks `Change plan` and `Check first` 50/50 above a full-width 44px `Start plan` button; DOM order matches visual order. |

## Viewports
- Desktop 1280×800: full-width card inside 720px thread column with right-grouped 3-tier footer.
- Tablet 820×1180: same 720px card geometry inside collapsible rail layout.
- Mobile 390×844 and 320 reflow: compact 2-row 44px touch footer with full-width header copy.

## Components
- `src/lib/ui/blocks/PlanRunCard.svelte`
- `src/lib/ui/blocks/ApprovalCard.svelte`
- `src/lib/ui/blocks/ClarifyCard.svelte`
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/primitives/Input.svelte`

## Design system decisions
- Ported from `$lib/ds`: `PlanBlock.svelte` rewritten onto v4 `PlanRunCard` + `RunStateCard` + `Input` while keeping live `/agent-plans/:sid` polling and `POST /run` wiring.
- New in `$lib/ui`: `PlanRunCard.svelte` and `ApprovalCard.svelte` added to `$lib/ui/blocks/` with container-query mobile-adaptive footers.
- Route-local: `src/lib/chat/PlanBlock.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
