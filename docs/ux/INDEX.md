# User stories

Every user-facing flow in Nomi, one story per file in [`flows/`](flows/). Read the story before you change a page, and update it in the same PR.

49 stories · 18 designed · 28 proposed · 3 building · 0 shipped

## How this works

- **Add a story:** `node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>` picks the next free id, writes the file from [`flows/_TEMPLATE.md`](flows/_TEMPLATE.md) and adds its row here. Ids are never reused or renumbered; a new area gets a new domain.
- **Statuses:**
  - `proposed`: the story and acceptance are agreed.
  - `designed`: it works in `/redesign` and `/ds`, with happy path, states, viewports and `$lib/ui` components written down. States still marked "Not designed yet" are allowed here.
  - `building`: the production route is moving to `$lib/ui` (needs the PR number, and every state designed).
  - `shipped`: the production route renders with `$lib/ui`, has a Playwright e2e and every verification box is ticked.
  - `deprecated`: replaced; "Superseded by" names the new story.
- **Same PR:** a new page needs a story; a changed flow updates its story; a component promoted to `$lib/ui` names the stories that use it.
- **Enforced by** `frontend-new/src/lib/ui/lint/uxFlowLint.test.ts`: this table and `flows/` stay in sync, every user-facing page is covered, every route and `src/lib/ui` path exists, and each status has the detail it needs.

## AUTH — Sign-up, sign-in and legal

| ID | Story | Routes | Status |
|---|---|---|---|
| [AUTH-01](flows/AUTH-01-welcome.md) | Understand Nomi before signing up | `/welcome` | `proposed` |
| [AUTH-02](flows/AUTH-02-register-and-verify.md) | Create an account and verify my email | `/(auth)/register`, `/(auth)/verify` | `proposed` |
| [AUTH-03](flows/AUTH-03-sign-in.md) | Sign in and pick up where I left off | `/(auth)/sign-in` | `designed` |
| [AUTH-04](flows/AUTH-04-reset-password.md) | Reset a forgotten password | `/(auth)/forgot-password`, `/(auth)/reset-password` | `designed` |
| [AUTH-05](flows/AUTH-05-accept-invite.md) | Join a workspace from an invite | `/(auth)/invite/[code]` | `proposed` |
| [AUTH-06](flows/AUTH-06-first-run.md) | Set up my workspace on first run | `/(auth)/first-run` | `designed` |
| [AUTH-07](flows/AUTH-07-legal-consent.md) | Agree to the terms knowingly, and again when they change | `/(auth)/register`, `/(app)/settings/legal` | `proposed` |
| [AUTH-08](flows/AUTH-08-read-legal-and-unsubscribe.md) | Read a legal document or unsubscribe without signing in | `/legal`, `/legal/[doc]`, `/legal/[doc]/v/[version]`, `/unsubscribe/[token]` | `proposed` |

## HOME — Home and crew

| ID | Story | Routes | Status |
|---|---|---|---|
| [HOME-01](flows/HOME-01-home-composer.md) | Start from one calm composer | `/(app)` | `designed` |
| [HOME-02](flows/HOME-02-crew-list.md) | Chat with any crew member directly | `/(app)/chats` | `designed` |
| [HOME-03](flows/HOME-03-command-palette.md) | Jump anywhere with ⌘K | `/(app)` | `designed` |
| [HOME-04](flows/HOME-04-switch-workspace.md) | Switch between personal and client workspaces | `/(app)`, `/(app)/settings/workspaces` | `designed` |
| [HOME-05](flows/HOME-05-custom-crew.md) | Create and tune my own crew member | `/(app)/settings/crew` | `proposed` |

## CHAT — Chat with the crew

| ID | Story | Routes | Status |
|---|---|---|---|
| [CHAT-01](flows/CHAT-01-send-and-watch.md) | Send a message and watch the crew work | `/(app)/chat/[id]`, `/(app)/chat/new` | `designed` |
| [CHAT-02](flows/CHAT-02-approve-a-plan.md) | Approve a plan before the crew runs it | `/(app)/chat/[id]` | `proposed` |
| [CHAT-03](flows/CHAT-03-text-responses.md) | Read text replies clearly: prose, code, tables and sources | `/(app)/chat/[id]` | `proposed` |
| [CHAT-04](flows/CHAT-04-files-and-voice.md) | Attach files or speak, with honest limits | `/(app)/chat/[id]` | `proposed` |
| [CHAT-05](flows/CHAT-05-message-actions.md) | Copy, rate, edit, retry or delete a message | `/(app)/chat/[id]` | `proposed` |
| [CHAT-06](flows/CHAT-06-long-threads.md) | Keep long multi-crew threads under control | `/(app)/chat/[id]` | `proposed` |
| [CHAT-07](flows/CHAT-07-weak-connection.md) | Keep working on a weak connection | `/(app)/chat/[id]` | `proposed` |
| [CHAT-08](flows/CHAT-08-share-a-chat.md) | Share a read-only chat link | `/(app)/chat/[id]`, `/shared/[token]` | `proposed` |
| [CHAT-09](flows/CHAT-09-specialist-cards.md) | See specialist results as clear cards | `/(app)/chat/[id]` | `proposed` |
| [CHAT-10](flows/CHAT-10-artifact-responses.md) | Open what the crew made: files, designs, decks and builds | `/(app)/chat/[id]` | `proposed` |
| [CHAT-11](flows/CHAT-11-honest-failures.md) | Understand when a reply fails or stops | `/(app)/chat/[id]` | `proposed` |

## BUILD — Build workspace and studios

| ID | Story | Routes | Status |
|---|---|---|---|
| [BUILD-01](flows/BUILD-01-build-workspace.md) | Build an app with Koda and watch the preview | `/(app)/projects/[id]` | `designed` |
| [BUILD-02](flows/BUILD-02-design-with-sora.md) | Compare and pick a design with Sora | `/(app)/chat/[id]/design` | `proposed` |
| [BUILD-03](flows/BUILD-03-deck-studio.md) | Review and export a deck | `/(app)/projects/[id]` | `proposed` |
| [BUILD-04](flows/BUILD-04-video-studio.md) | Review and export a video | `/(app)/projects/[id]` | `proposed` |
| [BUILD-05](flows/BUILD-05-code-and-console.md) | Read the code and the live logs | `/(app)/projects/[id]` | `designed` |
| [BUILD-06](flows/BUILD-06-data-and-ops.md) | Inspect data, secrets and health | `/(app)/projects/[id]` | `designed` |
| [BUILD-07](flows/BUILD-07-publish-and-export.md) | Publish, roll back, or take my code with me | `/(app)/projects/[id]` | `designed` |
| [BUILD-08](flows/BUILD-08-presence-and-cursors.md) | See who is here and where they are looking | `/(app)/projects/[id]` | `proposed` |
| [BUILD-09](flows/BUILD-09-turn-queue-and-requests.md) | Take turns with Koda and approve publishes together | `/(app)/projects/[id]` | `proposed` |

## APPS — Apps hub

| ID | Story | Routes | Status |
|---|---|---|---|
| [APPS-01](flows/APPS-01-apps-list.md) | Find and open my apps | `/(app)/projects` | `designed` |
| [APPS-02](flows/APPS-02-create-or-import.md) | Create a new app or import a repo | `/(app)/projects` | `designed` |
| [APPS-03](flows/APPS-03-manage-an-app.md) | Rename, move, transfer or delete an app | `/(app)/projects` | `proposed` |
| [APPS-04](flows/APPS-04-usage-and-issues.md) | Check traffic, usage and problems of a live app | `/(app)/projects/[id]` | `proposed` |

## INBOX — Inbox and approvals

| ID | Story | Routes | Status |
|---|---|---|---|
| [INBOX-01](flows/INBOX-01-approvals-and-reminders.md) | Handle everything that needs me in one inbox | `/(app)/inbox` | `designed` |
| [INBOX-02](flows/INBOX-02-notifications.md) | Get calm notifications when work finishes or needs me | `/(app)/inbox`, `/(app)/settings/notifications` | `proposed` |

## SET — Settings

| ID | Story | Routes | Status |
|---|---|---|---|
| [SET-01](flows/SET-01-profile-and-preferences.md) | Set my profile, language and theme | `/(app)/settings`, `/(app)/settings/general`, `/(app)/settings/profile` | `designed` |
| [SET-02](flows/SET-02-models-and-keys.md) | Choose models or bring my own key | `/(app)/settings/models` | `designed` |
| [SET-03](flows/SET-03-memory-and-personality.md) | See and edit what Nomi remembers | `/(app)/settings/memory` | `proposed` |
| [SET-04](flows/SET-04-connections.md) | Connect and disconnect my tools | `/(app)/settings/connections` | `proposed` |
| [SET-05](flows/SET-05-plan-and-billing.md) | Understand my plan, credits and payments | `/(app)/settings/plan` | `designed` |
| [SET-06](flows/SET-06-workspace-data-and-account.md) | Manage a workspace, export my data or delete my account | `/(app)/settings/workspaces`, `/(app)/settings/workspaces/[id]`, `/(app)/settings/legal` | `proposed` |

## SYS — System states

| ID | Story | Routes | Status |
|---|---|---|---|
| [SYS-01](flows/SYS-01-recovery-screens.md) | Recover from maintenance, errors and limits | `/maintenance` | `proposed` |

## MARKET — Waitlist, manifesto and the closed beta

| ID | Story | Routes | Status |
|---|---|---|---|
| [MARKET-01](flows/MARKET-01-join-the-waitlist.md) | Join the waitlist before launch | `/(public)/waitlist`, `/(public)/waitlist/joined` | `building` |
| [MARKET-02](flows/MARKET-02-read-the-manifesto.md) | Read the manifesto as a book | `/(public)/manifesto` | `building` |
| [MARKET-03](flows/MARKET-03-beta-closed-letter.md) | Learn the beta closed and take your work | `/(public)/beta-closed` | `building` |
