# CHAT-01 — Send a message and watch the crew work

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`, `/(app)/chat/new`
- **Backend:** `sessions.rs`, `message_steps.rs`, `realtime.rs`, `model_options.rs`
- **Preview:** `/redesign?view=chat`
- **Flow:** `docs/ux/flows/CHAT-01-send-and-watch.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat.e2e.ts`

## User story
As a builder, I want to send a message and see what the crew is really doing until the reply lands, so that I trust the work.

## Acceptance
- The thinking timeline names the real tool and target ("Reading bca-sep-2026.pdf · page 4 of 12").
- The view follows new messages unless I scrolled up, then offers an interruptible "Jump to latest" pill.
- Stop ends the run; nothing arrives after Stop.
- Picking crew, model and thinking level is possible from the composer.

## Happy path
1. Open a new chat (`/(app)/chat/new`) or an existing thread (`/(app)/chat/[id]`).
2. Pick crew (`@mention`), model, and thinking level; attach files if needed.
3. Send; newly sent user turn animates cleanly (`180ms`, `--nv-ease-out`), live WebSocket stream updates thinking phase, tool progress, and reply tokens in real time.
4. Reply arrives with structured v4 agent response cards and follow-up chips; tap one to continue.
5. Open any generated app directly from the reply's project launch card (`MessageArtifactCard`) or desktop top-bar chip.

## States
| State | Behaviour |
|---|---|
| **Empty** | `/(app)/chat/new` centers the Nomi mascot, title, and starter prompts with a calm 2-beat entrance (`0ms` lead, `60ms` starters, instant under reduced motion). |
| **Loading** | Live thinking indicator and streaming text with a Stop button (`Escape` or click) while the crew runs; never animates individual streaming token chunks. |
| **Error** | Inline v4 `RunStateCard` explaining the cause in plain words with one-click Retry, Switch model, or Top up — zero raw HTTP status codes (see CHAT-11). |
| **Populated** | Centered 720px thread inside v4 `AppShell` (`ChatWorkspaceShell`), aura-rimmed `AuraChatComposer`, minimalist top header (bare mascot + name, Group Members popover/sheet, Share button on the left of the trailing cluster, and Chat options), and all 11 v4 agent response blocks. |
| **Mobile** | Full-bleed `100dvh` thread with borderless floating glassy `MobileChatHeader` (`[←]` · centered `[Mascot(s) + Crew/Group name]` pill · `[Share | ⋯]`), expanding Aura composer pill with `[+]` Tools sheet (`Attach`, `Model & thinking`, `Bring crew`), circular bottom-right jump-to-latest button, 100% `$lib/ui/` clarify/plan/connect/file sheets, and zero legacy `$lib/ds/` mobile overlays. |

## Viewports
- Desktop 1280×800: 54px spine + 256px workspace rail + centered 720px thread + optional 300ms slide-in `FileViewer` drawer.
- Tablet 820×1180: collapsible rail drawer + full thread column.
- Mobile 390×844 and 320 reflow: full-bleed thread, floating glassy topbar, expanding Aura composer, bottom-right jump button, no tab bar, zero horizontal overflow.

## Components
- `src/lib/ui/shells/AppShell.svelte`
- `src/lib/ui/blocks/ChatTurn.svelte`
- `src/lib/ui/blocks/ThinkingTimeline.svelte`
- `src/lib/ui/blocks/MessageArtifactCard.svelte`
- `src/lib/ui/blocks/RunStateCard.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: live WebSocket turn reducer, outbox, follow-ups, and model/vision picker preserved inside `ChatView.svelte` while upgrading all reply blocks, workspace chrome, error cards, and transitions onto `$lib/ui`.
- New in `$lib/ui`: interruptible `Jump to latest` pill transitions, 300ms `--nv-ease-drawer` file drawer entrance, and `MessageArtifactCard` auto-open countdown.
- Route-local: `src/routes/(app)/ChatWorkspaceShell.svelte`, `src/lib/chat/AuraChatComposer.svelte`, `src/lib/chat/MobileChatHeader.svelte`, `src/lib/chat/MobileChatSheets.svelte`, and desktop top bar in `src/routes/(app)/chat/[id]/+page.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
