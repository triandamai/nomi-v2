# User stories

Every user-facing flow in Nomi, one story per file in [`flows/`](flows/). Read the story before you change a page, and update it in the same PR.

- **Master End-to-End Flow & Crew Agent Map (`KAN-69`):** [`END-TO-END-FLOW.md`](END-TO-END-FLOW.md) — full logged-out → onboarding → home/chat → build → deploy → export journey, Mermaid diagrams, and crew agent responsibilities at every step.

55 stories · 10 designed · 12 proposed · 8 building · 25 shipped

## How this works

- **Add a story (+ `.flow.json` manifest):** `node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>` picks the next free id, writes both `flows/<ID>-<slug>.md` and `flows/<ID>-<slug>.flow.json` (starter frames + connected flow arrows), and adds its row here. Ids are never reused or renumbered; a new area gets a new domain.
- **Capture real Dark & Light screenshots:** Code is the single source of truth — zero `.pen` files live under `docs/ux/flows/`. After building or updating a route on `$lib/ui/`, run `cd frontend-new && npm run build && npm run flows:snap` to auto-capture real Dark & Light WebP screenshots (`1280×800` desktop + `390×844` mobile) into `docs/ux/flows/captures/<ID>/` and sync `<ID>-<slug>.flow.json`.
- **Preview & edit flows visually:** Open `/flows` locally (`http://localhost:5175/flows`) or on the live staging/production `nomi-gallery` Cloudflare link to browse every story's screenshot-captured flow canvas, toggle Dark/Light captures, edit frames/arrows, and save directly back to the repo.
- **Statuses:**
  - `proposed`: the story and acceptance are agreed.
  - `designed`: it works in `/redesign` and `/ds`, with happy path, states, viewports and `$lib/ui` components written down. States still marked "Not designed yet" are allowed here.
  - `building`: the production route is moving to `$lib/ui` (needs the PR number, and every state designed).
  - `shipped`: the production route renders with `$lib/ui`, has a Playwright e2e and every verification box is ticked.
  - `deprecated`: replaced; "Superseded by" names the new story.
- **Same PR:** a new page needs a story; a changed flow updates its story, `.flow.json`, and captured screenshots; a component promoted to `$lib/ui` names the stories that use it.
- **Enforced by** `frontend-new/src/lib/ui/lint/uxFlowLint.test.ts`: this table and `flows/` stay in sync, zero `.pen` files exist under `docs/ux/flows/`, every `.flow.json` and referenced capture WebP exists and is valid, every user-facing page is covered, every route and `src/lib/ui` path exists, and each status has the detail it needs.

## AUTH — Sign-up, sign-in and legal

| ID | Story | Routes | Status |
|---|---|---|---|
| [AUTH-01](flows/AUTH-01-welcome.md) | Understand Nomi before signing up | `/welcome` | `proposed` |
| [AUTH-02](flows/AUTH-02-register-and-verify.md) | Create an account and verify my email | `/(auth)/register`, `/(auth)/verify` | `designed` |
| [AUTH-03](flows/AUTH-03-sign-in.md) | Sign in and pick up where I left off | `/(auth)/sign-in` | `designed` |
| [AUTH-04](flows/AUTH-04-reset-password.md) | Reset a forgotten password | `/(auth)/forgot-password`, `/(auth)/reset-password` | `designed` |
| [AUTH-05](flows/AUTH-05-accept-invite.md) | Join a workspace from an invite | `/(auth)/invite/[code]` | `designed` |
| [AUTH-06](flows/AUTH-06-first-run.md) | Set up my workspace on first run | `/(auth)/first-run` | `designed` |
| [AUTH-07](flows/AUTH-07-legal-consent.md) | Agree to the terms knowingly, and again when they change | `/(auth)/register`, `/(app)/settings/legal` | `proposed` |
| [AUTH-08](flows/AUTH-08-read-legal-and-unsubscribe.md) | Read a legal document or unsubscribe without signing in | `/legal`, `/legal/[doc]`, `/legal/[doc]/v/[version]`, `/unsubscribe/[token]` | `proposed` |

## HOME — Home and crew

| ID | Story | Routes | Status |
|---|---|---|---|
| [HOME-01](flows/HOME-01-home-composer.md) | Start from one calm composer | `/(app)` | `building` |
| [HOME-02](flows/HOME-02-crew-list.md) | Chat with any crew member directly | `/(app)/chats` | `shipped` |
| [HOME-03](flows/HOME-03-command-palette.md) | Jump anywhere with ⌘K | `/(app)` | `building` |
| [HOME-04](flows/HOME-04-switch-workspace.md) | Switch between personal and client workspaces | `/(app)`, `/(app)/settings/workspaces` | `building` |
| [HOME-05](flows/HOME-05-custom-crew.md) | Create and tune my own crew member | `/(app)/settings/crew` | `building` |
| [HOME-06](flows/HOME-06-explore-and-remix.md) | Start from a template or remix a community app | `/(app)`, `/(app)/projects/[id]` | `building` |

## CHAT — Chat with the crew

| ID | Story | Routes | Status |
|---|---|---|---|
| [CHAT-01](flows/CHAT-01-send-and-watch.md) | Send a message and watch the crew work | `/(app)/chat/[id]`, `/(app)/chat/new` | `shipped` |
| [CHAT-02](flows/CHAT-02-approve-a-plan.md) | Approve a plan before the crew runs it | `/(app)/chat/[id]` | `shipped` |
| [CHAT-03](flows/CHAT-03-text-responses.md) | Read text replies clearly: prose, code, tables and sources | `/(app)/chat/[id]` | `shipped` |
| [CHAT-04](flows/CHAT-04-files-and-voice.md) | Attach files or speak, with honest limits | `/(app)/chat/[id]` | `shipped` |
| [CHAT-05](flows/CHAT-05-message-actions.md) | Copy, rate, edit, retry or delete a message | `/(app)/chat/[id]` | `shipped` |
| [CHAT-06](flows/CHAT-06-long-threads.md) | Keep long multi-crew threads under control | `/(app)/chat/[id]` | `shipped` |
| [CHAT-07](flows/CHAT-07-weak-connection.md) | Keep working on a weak connection | `/(app)/chat/[id]` | `shipped` |
| [CHAT-08](flows/CHAT-08-share-a-chat.md) | Share a read-only chat link | `/(app)/chat/[id]`, `/shared/[token]` | `shipped` |
| [CHAT-09](flows/CHAT-09-specialist-cards.md) | See specialist results as clear cards | `/(app)/chat/[id]` | `shipped` |
| [CHAT-10](flows/CHAT-10-artifact-responses.md) | Open what the crew made: files, designs, decks and builds | `/(app)/chat/[id]` | `shipped` |
| [CHAT-11](flows/CHAT-11-honest-failures.md) | Understand when a reply fails or stops | `/(app)/chat/[id]` | `shipped` |

## BUILD — Build workspace and studios

| ID | Story | Routes | Status |
|---|---|---|---|
| [BUILD-01](flows/BUILD-01-build-workspace.md) | Build an app with Koda and watch the preview | `/(app)/projects/[id]` | `shipped` |
| [BUILD-02](flows/BUILD-02-design-with-sora.md) | Compare and pick a design with Sora | `/(app)/chat/[id]/design` | `shipped` |
| [BUILD-03](flows/BUILD-03-deck-studio.md) | Review and export a deck | `/(app)/projects/[id]` | `shipped` |
| [BUILD-04](flows/BUILD-04-video-studio.md) | Review and export a video | `/(app)/projects/[id]` | `shipped` |
| [BUILD-05](flows/BUILD-05-code-and-console.md) | Read the code and the live logs | `/(app)/projects/[id]` | `shipped` |
| [BUILD-06](flows/BUILD-06-data-and-ops.md) | Inspect data, secrets and health | `/(app)/projects/[id]` | `shipped` |
| [BUILD-07](flows/BUILD-07-publish-and-export.md) | Publish, roll back, or take my code with me | `/(app)/projects/[id]` | `shipped` |
| [BUILD-08](flows/BUILD-08-presence-and-cursors.md) | See who is here and where they are looking | `/(app)/projects/[id]` | `shipped` |
| [BUILD-09](flows/BUILD-09-turn-queue-and-requests.md) | Take turns with Koda and approve publishes together | `/(app)/projects/[id]` | `shipped` |

## APPS — Apps hub

| ID | Story | Routes | Status |
|---|---|---|---|
| [APPS-01](flows/APPS-01-apps-list.md) | Find and open my apps | `/(app)/projects` | `shipped` |
| [APPS-02](flows/APPS-02-create-or-import.md) | Create a new app or import a repo | `/(app)/projects` | `shipped` |
| [APPS-03](flows/APPS-03-manage-an-app.md) | Rename, move, transfer or delete an app | `/(app)/projects` | `shipped` |
| [APPS-04](flows/APPS-04-usage-and-issues.md) | Check traffic, usage and problems of a live app | `/(app)/projects/[id]` | `shipped` |

## INBOX — Inbox and approvals

| ID | Story | Routes | Status |
|---|---|---|---|
| [INBOX-01](flows/INBOX-01-approvals-and-reminders.md) | Handle everything that needs me in one inbox | `/(app)/inbox` | `designed` |
| [INBOX-02](flows/INBOX-02-notifications.md) | Get calm notifications when work finishes or needs me | `/(app)/inbox`, `/(app)/settings/notifications` | `proposed` |
| [INBOX-03](flows/INBOX-03-routines.md) | Hand the crew work that repeats | `/(app)/schedule` | `designed` |

## SET — Settings

| ID | Story | Routes | Status |
|---|---|---|---|
| [SET-01](flows/SET-01-profile-and-preferences.md) | Set my profile, language and theme | `/(app)/settings`, `/(app)/settings/general`, `/(app)/settings/profile` | `designed` |
| [SET-02](flows/SET-02-models-and-keys.md) | Choose models or bring my own key | `/(app)/settings/models` | `designed` |
| [SET-03](flows/SET-03-memory-and-personality.md) | See and edit what Nomi remembers | `/(app)/settings/memory` | `proposed` |
| [SET-04](flows/SET-04-connections.md) | Connect and disconnect my tools | `/(app)/settings/connections` | `proposed` |
| [SET-05](flows/SET-05-plan-and-billing.md) | Understand my plan, credits and payments | `/(app)/settings/plan` | `designed` |
| [SET-06](flows/SET-06-workspace-data-and-account.md) | Manage a workspace, export my data or delete my account | `/(app)/settings/workspaces`, `/(app)/settings/workspaces/[id]`, `/(app)/settings/legal` | `proposed` |
| [SET-07](flows/SET-07-gen-ui-source.md) | Choose a Generative UI source | `/(app)/settings/gen-ui` | `proposed` |
| [SET-08](flows/SET-08-skills.md) | Teach the crew a skill | `/(app)/settings/skills` | `proposed` |
| [SET-09](flows/SET-09-docs-help-and-community.md) | Find an answer or ask the team | `/docs`, `/docs/[slug]`, `/(app)/settings/help` | `proposed` |

## SYS — System states

| ID | Story | Routes | Status |
|---|---|---|---|
| [SYS-01](flows/SYS-01-recovery-screens.md) | Recover from maintenance, errors and limits | `/maintenance` | `proposed` |

## MARKET — Waitlist, manifesto and the closed beta

| ID | Story | Routes | Status |
|---|---|---|---|
| [MARKET-01](flows/MARKET-01-join-the-waitlist.md) | Join the waitlist before launch | `/(public)/waitlist`, `/(public)/waitlist/joined`, `/(public)/waitlist/verify/[token]` | `building` |
| [MARKET-02](flows/MARKET-02-read-the-manifesto.md) | Read the manifesto as a book | `/(public)/manifesto` | `building` |
| [MARKET-03](flows/MARKET-03-beta-closed-letter.md) | Learn the beta closed and take your work | `/(public)/beta-closed` | `building` |
| [MARKET-04](flows/MARKET-04-try-the-demo.md) | Build an app in the no-login demo | `/(play)/play` | `building` |
