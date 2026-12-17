# HOME-05 — Create and tune my own crew member

- **Status:** `building`
- **Domain:** HOME
- **Routes:** `/(app)/settings/crew`
- **Backend:** `crew_settings.rs`, `crew_skills.rs`, `dynamic_agents.rs`, `agent_permissions.rs`
- **Preview:** `/ds`
- **Flow:** `docs/ux/flows/HOME-05-custom-crew.flow.json`
- **PR:** `#564`
- **E2E:** `frontend-new/e2e/backend/settings-crew.e2e.ts`

## User story
As a power user, I want to create a crew member with its own personality, skills and tool permissions, so that it works the way my business does.

## Acceptance
- Create a custom crew member through a calm 2-step wizard (1. What's the job? 2. Name, colour, and mascot shape) with live mascot preview and zero duplicate job fields.
- Edit a custom crew member's instructions (`soul.md`), pause/resume active state, tune per-tool permissions (`Allow`, `Ask`, `Never`), and restore any saved instruction version from History.
- Pause, save, and permission changes confirm calmly; deleting asks for explicit confirmation and removes the custom crew cleanly from the rail and mention lists.

## Happy path
1. Click `+` next to search in the Crew sidebar (or New crew on mobile) to open `NewAgentDialog`.
2. Step 1 ("What's the job?"): describe the role or tap a starter pill; live mascot preview sits vertically centered beside the form.
3. Step 2 ("Give it a name and a look"): enter the name, pick a colour swatch and a mascot shape, and click **Make it** to create the custom crew and open its 1:1 DM.
4. Right-click (or two-finger tap / options menu) a custom crew row and open **Edit crew** (`CustomAgentDialog`).
5. Toggle Active/Paused in the header card, or switch between **Instructions**, **Permissions** (`Allow / Ask / Never` per tool), and **History** (view saved versions and **Restore** any prior snapshot).
6. Click **Remove crew** and confirm in the dialog to delete the custom crew member.

## States
| State | Behaviour |
|---|---|
| **Empty** | New workspace shows core crew + `+` trigger; Permissions and History tabs show calm single-line empty explanations when no tool permissions or saved versions exist yet. |
| **Loading** | Dialog header and tab panels show calm loading copy while fetching `soul.md`, tool permissions, and version history in parallel; action buttons disable cleanly while saving or restoring. |
| **Error** | Inline plain-human error copy inside the dialog with input preserved — zero raw HTTP status numbers or backend error slugs. |
| **Populated** | Custom crew rows display their chosen shape and colour tone across sidebar, mobile `/chats`, `@` mention picker, group avatar stacks, and chat headers; `CustomAgentDialog` exposes Active/Paused switch, Instructions (`vN`), Permissions segmented controls, and History restore list. |
| **Mobile** | Both `NewAgentDialog` and `CustomAgentDialog` render as swipe-to-dismiss v4 `Dialog` bottom sheets with full-width stacked footers under 440px and `>= 16px` touch inputs. |

## Viewports
- Desktop 1280×800: centered v4 `Dialog` (`NewAgentDialog` split preview + form; `CustomAgentDialog` 3-tab `Segmented` modal).
- Tablet 820×1180: centered modal with generous tap targets and comfortable vertical scrolling inside tab panels.
- Mobile 390×844 and 320 reflow: bottom-sheet `Dialog` with wrapped mascot shape grid, stacked permission rows, and full-width action buttons with zero horizontal overflow.

## Components
- `src/lib/ui/primitives/Dialog.svelte`
- `src/lib/ui/primitives/Button.svelte`
- `src/lib/ui/primitives/Segmented.svelte`
- `src/lib/ui/primitives/Switch.svelte`
- `src/lib/ui/primitives/Badge.svelte`

## Design system decisions
- Ported from `$lib/ds`: custom crew CRUD (`POST /crew`, `GET/PUT/PATCH/DELETE /crew/[type]`) moved onto pure `$lib/ui/` dialogs with `Mascot` live shape/tone support.
- New in `$lib/ui`: none (reuses `Dialog`, `Button`, `Segmented`, `Switch`, `Badge`).
- Route-local: `src/routes/(app)/NewAgentDialog.svelte`, `src/routes/(app)/CustomAgentDialog.svelte`, `src/routes/(app)/crew/[type]/+server.ts`.

## Verification
- [ ] Desktop, tablet and mobile in dark and light
- [ ] Every state above reachable and checked
- [ ] Production route on `$lib/ui` with a Playwright e2e
