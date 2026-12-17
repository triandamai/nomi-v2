# CHAT-10 — Open what the crew made: files, designs, decks and builds

- **Status:** `shipped`
- **Domain:** CHAT
- **Routes:** `/(app)/chat/[id]`
- **Backend:** `session_files.rs`, `design_studio.rs`, `project_build.rs`, `deploy.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/CHAT-10-artifact-responses.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/chat-project.e2e.ts`

## User story
As a builder, I want generated files, Sora's designs, decks and videos, and Koda's build and deploy status to appear as cards I can open, so that every result is one tap away.

## Acceptance
- Generated files and downloads (`ChatMadeFiles` from live `file_generating`/`file_ready`/`file_failed` events + `MediaBlock kind="artifact"`) show filename, type, size/row count, live creation step, in-chat row/text Preview modal, Download, Remake, and Delete actions.
- Generated images (`MediaBlock kind="images"`) show responsive image grids and open in `ChatPhotoViewer` on tap.
- Project launch links (`MessageArtifactCard`) show Koda's mascot, project title, `Open` link, and an interruptible auto-open countdown with `Stay in chat` cancel action.

## Happy path
1. Ask Koda or Sora to build an app, deck, video, image set, or downloadable file.
2. Watch progress live; when ready, `MessageArtifactCard` or `MediaBlock` enters the thread smoothly.
3. Let the auto-open countdown navigate to `/projects/[id]`, click `Stay in chat` to cancel, or tap `Open` / the top-bar project pill anytime later.

## States
| State | Behaviour |
|---|---|
| **Empty** | Threads without created artifacts render zero artifact chrome. |
| **Loading** | Image generation displays a live making-image placeholder with elapsed timer; active builds show live step progress. |
| **Error** | Missing or failed artifact downloads show a plain human notice without raw HTTP status numbers. |
| **Populated** | `MessageArtifactCard` (with `href`, `countdownSeconds`, and `onStay`), `MediaBlock` (`images` and `artifact`), and linked project pill in the desktop top bar and mobile nav bar. |
| **Mobile** | Full-width 44px `Open` / `Stay in chat` controls and single-column image/file cards with zero overflow at `390px` and `320px`. |

## Viewports
- Desktop 1280×800: horizontal launch card with right-aligned `Stay in chat` + `Open` buttons and top-bar project pill.
- Tablet 820×1180: same launch card and responsive media grids.
- Mobile 390×844 and 320 reflow: stacked launch card with full-width 44px touch buttons and pinned mobile `ProjectChip`.

## Components
- `src/lib/ui/blocks/MessageArtifactCard.svelte`
- `src/lib/ui/blocks/MediaBlock.svelte`
- `src/lib/ui/blocks/ProgressBlock.svelte`
- `src/lib/ui/primitives/Button.svelte`

## Design system decisions
- Ported from `$lib/ds`: replaced legacy `ProjectCard` and `ArtifactBlock` in `ReplyBlocks.svelte` with v4 `MessageArtifactCard` and `MediaBlock`.
- New in `$lib/ui`: extended `MessageArtifactCard.svelte` with `href`, `openLabel`, `countdownSeconds`, `stayLabel`, and `onStay` props for real `ContentBlock::ProjectLink` sessions.
- Route-local: `src/lib/chat/ReplyBlocks.svelte`, `src/lib/chat/ChatView.svelte`.

## Verification
- [x] Desktop, tablet and mobile in dark and light verified live
- [x] Every state above reachable and checked
- [x] Production route on `$lib/ui` with a Playwright e2e
