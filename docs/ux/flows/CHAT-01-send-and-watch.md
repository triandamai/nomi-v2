# CHAT-01 — Send a message and watch the crew work

- **Status:** `designed`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`, `/(app)/chat/new`
- **Backend:** `sessions.rs`, `message_steps.rs`, `realtime.rs`, `model_options.rs`
- **Preview:** `/redesign?view=chat`
- **PR:** none yet
- **E2E:** none yet

## User story
As a builder, I want to send a message and see what the crew is really doing until the reply lands, so that I trust the work.

## Acceptance
- The thinking timeline names the real tool and target ("Reading bca-sep-2026.pdf · page 4 of 12").
- The view follows new messages unless I scrolled up, then offers "Jump to latest".
- Stop ends the run; nothing arrives after Stop.
- Picking crew, model and thinking level is possible from the composer.

## Happy path
1. Open a chat (Koda in the preview).
2. Pick crew, model and thinking level; attach if needed.
3. Send; the thinking timeline shows each step with its duration.
4. The reply arrives with follow-up chips; tap one to continue.
5. Open the app from the reply's project block (BUILD-01).

## States
| State | Behaviour |
|---|---|
| **Empty** | Not designed yet: a new chat with no messages. |
| **Loading** | Thinking timeline with a Stop button while streaming. |
| **Error** | Not designed yet: send failed, run failed, provider down (see CHAT-11). |
| **Populated** | BCA statement summary with Rp 1.850.000 net, QRIS table, preview block. |
| **Mobile** | Back to Crew, short labels, full-width launch button, wrapped composer footer, no tab bar. |

## Viewports
- Desktop 1280×800: thread centred in the stage, composer pinned.
- Tablet 820×1180: same, sidebar as overlay.
- Mobile 390×844 and 320 reflow: full-bleed thread, sticky header with Back.

## Components
- `src/lib/ui/blocks/ChatTurn.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/blocks/PromptComposer.svelte`
- `src/lib/ui/blocks/ModelPicker.svelte`
- `src/lib/ui/blocks/MessageArtifactCard.svelte`
- `src/lib/ui/shells/TopBar.svelte`

## Design system decisions
- Ported from `$lib/ds`: `$lib/ds/chat` `Thought`, `ThoughtSteps`, `JumpToLatest`, `StopHint`.
- New in `$lib/ui`: none.
- Route-local: chat header.

## Notes from the preview
- Preview bugs to avoid in production: Stop does not cancel the pending reply; the crew picker hides the sixth crew member.

## Verification
- [ ] Desktop, tablet and mobile in dark and light in the preview
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
