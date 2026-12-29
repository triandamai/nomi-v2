# End-to-End Product Flow & Crew Agent Map (`nomi.build`)

Canonical end-to-end journey across **logged-out** and **logged-in** surfaces of `https://nomi.build` (`https://app.nomi.build`), mapping every step from discovery and signup through workspace onboarding, crew chat, app building, live deployment, rollback, and code/data export — including **which crew agent acts at each step**.

- **Interactive visual canvas & live Dark/Light captures:** `/flows` ([`flow-staging.nomi.build/flows`](https://flow-staging.nomi.build/flows))
- **Per-screen user story specs & `.flow.json` manifests:** [`docs/ux/INDEX.md`](INDEX.md) (`51` stories across `AUTH`, `HOME`, `CHAT`, `BUILD`, `APPS`, `INBOX`, `SET`, `SYS`, `MARKET`)

---

## 1. Complete Nomi Crew Roster

Defined in `frontend-new/src/lib/ds/agents/crew.ts` (`shapes.ts`), mapped in `backend/crates/nomi-tool/src/crew_names.rs`, registered in `backend/crates/nomi-server/src/lib.rs` (`build_agent_registry_inner`), and seeded in `backend/crates/nomi-soul/src/catalog.rs`.

| Backend `agent_type` | UI `CrewId` | Display Name | Primary Role & Exact Responsibility | Defining Crate & Soul |
|---|---|---|---|---|
| `chitchat` | `nomi` | **Nomi** | Default lead (`is_default: true`, always enabled). Conversational companion, background wakeup synthesizer, and fallback router/delegator across the crew. | `nomi-agent-chitchat`, `nomi-soul/seed/agents/chitchat.md` |
| `planning` | `rena` | **Rena** | Product planner. Runs discovery (`ask_user`), creates projects (`create_project`), writes structured `agent_plans` & `save_design_brief`, tracks milestones, and triggers `publish_project`. | `nomi-agent-planning`, `nomi-soul/seed/agents/planning.md` |
| `design` | `sora` | **Sora** | Product & media designer. Generates 3 parallel visual directions (`DirectionReview`), builds interactive previews (`DesignReview`), owns `presentation` & `video` studios end-to-end, and writes `design_handoffs` (`design-system.json`) for Koda. | `nomi-agent-design`, `nomi-soul/seed/agents/design.md` |
| `coding` | `koda` | **Koda** | Full-stack developer. Consumes approved plans/design handoffs (or imported GitHub repos), writes/edits files in `ProjectStore`, provisions Relay tables/buckets/auth/functions, runs Boat/Nirvana sandbox or browser WebContainer checks, processes queued turns & Kanban issues, and executes `publish_project`. | `nomi-agent-coding`, `nomi-soul/seed/agents/coding.md` |
| `inspector` | `iris` | **Iris** | Read-only live/dev diagnostician. Runs `app_status`, `read_logs`, `list_tables`, and `query_database` (gated behind explicit `request_access` approval) and hands root-cause diagnoses to **Koda** for code fixes. | `nomi-agent-inspector`, `nomi-soul/seed/agents/inspector.md` |
| `money` | `dana` | **Dana** | Finance specialist. Extracts receipts/statements, tracks transactions, budgets, financial periods, and recurring subscriptions. | `nomi-agent-money`, `nomi-soul/seed/agents/money.md` |
| `reminders` | `kala` | **Kala** | Scheduling specialist. Creates, edits, and manages one-off reminders, recurring schedules, and background standing jobs. | `nomi-agent-reminders`, `nomi-soul/seed/agents/reminders.md` |
| `files` | `maya` | **Maya** | Document & attachment reader. Handles non-project messages with PDFs, spreadsheets, images, or voice notes; extracts content or generates downloadable artifacts (`made_files`). | `nomi-agent-files`, `nomi-soul/seed/agents/files.md` |
| `workspace` | `tara` | **Tara** | Connected Google Workspace operator (Gmail, Calendar, Docs, Sheets, Drive); pauses for explicit user approval before external sends or calendar invites. | `nomi-agent-workspace`, `nomi-soul/seed/agents/workspace.md` |
| `health` | `raga` | **Raga** | Fitness & workout specialist synced with connected Hevy accounts (workouts, lifts, routines, progress cards). | `nomi-agent-health`, `nomi-soul/seed/agents/health.md` |
| `personality` | `personality` | **Personality** | Core sub-agent that tunes, versions, and rolls back how Nomi speaks (`user_personality`). | `nomi-agent-personality`, `nomi-soul/seed/sub-agents/personality.md` |
| `supervisor` | `supervisor` | **Supervisor** | Core sub-agent (`is_delegation_target: false`) that reports live crew status and executes immediate `"stop"` commands across active turns and delegations. | `nomi-agent-supervisor`, `nomi-soul/seed/sub-agents/supervisor.md` |
| `<uuid>` (`is_dynamic`) | custom look | **Custom Crew** | User- or workspace-created agents (`dynamic_agents`), remixing a `base_agent_type` soul with scoped `ToolCatalog` skills and custom mascot shape/palette (`HOME-05`). | `nomi-agent-core/src/dynamic_agent.rs`, `crew_settings.rs` |

---

## 2. Master End-to-End Flow Diagram (Logged-Out → Logged-In → Build → Deploy → Export)

```mermaid
flowchart TD
    subgraph S1["1 · Logged-Out Discovery & Public Surfaces"]
        W["/welcome · Landing & Prompt Demo\n(AUTH-01 · No LLM turn; stashes ?q=)"]
        WL["/waitlist → /waitlist/joined → /waitlist/verify\n(MARKET-01 · Deterministic email verification)"]
        MF["/manifesto & /beta-closed\n(MARKET-02, MARKET-03)"]
        PL["/play · No-Login Demo Sandbox\n(MARKET-04 · Agents: Rena → Koda)"]
        LG["/legal/* · /unsubscribe/* · /maintenance\n(AUTH-08, SYS-01 · Deterministic)"]
        SH["/shared/[token] · Public Read-Only Chat\n(CHAT-08 · Deterministic snapshot)"]
    end

    subgraph S2["2 · Authentication & First-Run Onboarding"]
        REG["/register → /verify (6-digit OTP) or Google OAuth\n(AUTH-02, AUTH-07 · Legal & 18+ consent)"]
        SI["/sign-in · /forgot-password → /reset-password\n(AUTH-03, AUTH-04)"]
        INV["/invite/[code] · Join Workspace or Project\n(AUTH-05)"]
        FR["/first-run · 5-Step Workspace Setup\nname → role → business/team → heard_from → plan\n(AUTH-06 · Seeds PUT /api/memory/profile for ALL Crew)"]
    end

    subgraph S3["3 · Logged-In Home & Crew Routing (nomi_turn)"]
        HM["/(app) Home Composer · /chats Crew Directory · ⌘K\n(HOME-01..05 · Switch Workspace & Create Custom Crew)"]
        RT{"nomi_turn::run_locked_turn\n6-Tier Turn Router"}
    end

    subgraph S4["4 · Chat, Clarify, Plan & Approvals"]
        STOP["Supervisor: Immediate Stop"]
        FILE["Maya: Read PDF / Sheet / Voice\n(CHAT-04, CHAT-10)"]
        SPEC["Specialists: Dana · Kala · Tara · Raga · Nomi\n(CHAT-01, CHAT-03, CHAT-05..11)"]
        PLAN["Rena: Clarify (ask_user) → create_project\n→ Stage::PlanReview & save_design_brief\n(CHAT-02)"]
        INB["/inbox · Approvals, Reminders & Quiet Hours\n(INBOX-01, INBOX-02)"]
    end

    subgraph S5["5 · Build Workspace & Studios (/projects & /projects/[id])"]
        HUB["/projects · Apps Hub: Filter, Create or GitHub Import\n(APPS-01..03)"]
        SORA["Sora: 3 Visual Directions (/chat/[id]/design)\nSwap Palette → Select & Build → design-system.json\nor Deck/Video Studio (BUILD-02, BUILD-03, BUILD-04)"]
        KODA["Koda: Write Code + Relay DB/Auth/Storage\n+ Boat/Nirvana Sandbox or Browser WebContainer\n+ Live Preview & Code/Console (BUILD-01, BUILD-05)"]
        COLLAB["Multiplayer Presence, Live Cursors, Follow\n& Ordered Turn Queue (BUILD-08, BUILD-09)"]
        IRIS["Iris: Read-Only Logs, Health & DB Inspector\n(request_access gate) → Fixes to Koda\n(BUILD-06, APPS-04)"]
    end

    subgraph S6["6 · Deploy, Custom Domains & Rollback (BUILD-07)"]
        PUBREQ{"Owner/Admin or\nMember Publish Request?"}
        APPROVE["Owner Approves Publish Request\n(BUILD-09 · publish_requests)"]
        DEPLOY["Publish Pipeline (User UI or Rena/Koda publish_project)\n• Stateless / Relay → Cloudflare Workers for Platforms\n  (<slug>.apps.nomi.build + KV Custom Domains)\n• Stateful SQLite/PG → Shipyard Container"]
        LIVE["Live App URL + Traffic/Usage/Issues + 1s Zero-Rebuild Rollback\n(BUILD-07, APPS-04)"]
    end

    subgraph S7["7 · Export, Data Portability & Offboarding"]
        EXP_CODE["Project Repo & DB Export (BUILD-07, SET-04)\n• Download full source .zip\n• Push commits to new/existing GitHub repo\n• Download .sql database dump\n• Export Sora PDF/PPTX/MP4"]
        EXP_DATA["Settings · Memory, Models/BYOK, Plan & UU PDP Portability\n(SET-01..07)\n• Async nomi-data.zip account export\n• 30-day grace account deletion & /sign-out"]
    end

    W -->|"Try prompt / Sign up"| REG
    W -->|"Sign in"| SI
    W -->|"No-login demo"| PL
    WL -->|"Invite / Launch open"| REG
    INV -->|"New or signed-out user"| REG
    INV -->|"Signed-in accept"| HM
    REG --> FR
    SI -->|"Onboarding incomplete"| FR
    SI -->|"Returning user"| HM
    FR -->|"Profile memory seeded"| HM

    HM --> RT
    RT -->|"1. 'stop' command"| STOP
    RT -->|"2. Deck / Video project"| SORA
    RT -->|"3. Non-project file / voice"| FILE
    RT -->|"4. Build intent (wants_to_build)"| PLAN
    RT -->|"5. @Mention / 6. Intent classifier"| SPEC
    SPEC <-->|"External action approval"| INB

    HUB -->|"New app / Import GitHub repo"| PLAN
    PLAN -->|"User clicks Run Plan (Sora enabled)"| SORA
    PLAN -->|"Run Plan (Sora skipped / direct code)"| KODA
    SORA -->|"Build with Design X → (0-LLM handoff)"| KODA
    KODA <--> COLLAB
    KODA <-->|"Diagnose logs / DB"| IRIS

    KODA -->|"Ready to ship"| PUBREQ
    PUBREQ -->|"Owner / Admin"| DEPLOY
    PUBREQ -->|"Non-admin builder"| APPROVE
    APPROVE --> DEPLOY
    DEPLOY --> LIVE
    LIVE -->|"Ask Koda to fix / Roll back to vN"| KODA

    KODA --> EXP_CODE
    LIVE --> EXP_CODE
    SORA --> EXP_CODE
    HM --> EXP_DATA
```

---

## 3. Agent Handoff Sequence (`Onboarding → Build → Deploy → Export`)

```mermaid
sequenceDiagram
    autonumber
    actor User as Builder (Logged out → Logged in)
    participant Auth as Auth & First-Run (/register, /first-run)
    participant Router as Turn Router (nomi_turn)
    participant Nomi as Nomi (chitchat)
    participant Rena as Rena (planning)
    participant Sora as Sora (design)
    participant Koda as Koda (coding)
    participant Iris as Iris (inspector)
    participant Deploy as Cloudflare / Shipyard + GitHub Export

    User->>Auth: Sign up (Google or 6-digit OTP) + accept Terms/Privacy (18+)
    User->>Auth: Complete /first-run (name, role, business_type, team_size, heard_from)
    Auth->>Router: PUT /api/memory/profile (seeds context for all crew turns)
    User->>Router: Prompt on Home ("Buatkan aplikasi kasir QRIS Warung Kopi")
    Router->>Nomi: Detect wants_to_build → move_to_new_project + post ProjectLink card
    Router->>Rena: Delegate initial turn in new project session
    Rena->>User: Clarify scope (ask_user) → write agent_plans (PlanReview) + save_design_brief
    User->>Rena: Approve & click "Run Plan" (Stage::PlanAgreed)
    alt Web app with Sora enabled
        Rena->>Sora: Delegate design brief
        Sora->>User: Render 3 side-by-side directions (/chat/[id]/design)
        User->>Sora: Optional palette swap / feedback → click "Build with Design 2 →"
        Sora->>Koda: Atomic 0-LLM design-system.json handoff (ReadyToBuild)
    else Presentation or Video project
        Sora->>User: Build & revise slides/scenes in Studio → export PDF/PPTX/MP4
    else Direct code / imported GitHub repo
        Rena->>Koda: Delegate approved plan directly
    end
    Koda->>Koda: Write files to ProjectStore + configure Relay DB/Auth + boot Sandbox preview
    Koda->>User: Stream MilestoneCard (v1 ready) + live preview on /projects/[id]
    opt Runtime error or data check
        User->>Iris: Ask about live/dev issue → approve request_access
        Iris->>Koda: Read logs/tables (read-only) & delegate root-cause fix
    end
    User->>Deploy: Click Publish (or ask Rena/Koda → publish_project; owner approves if member)
    Deploy->>User: Build artifact → deploy to <slug>.apps.nomi.build (1s rollback ready)
    User->>Deploy: Open Export → Download .zip, Push to GitHub repo, or Dump .sql
```

---

## 4. Stage-by-Stage Reference (Auth State, Routes, Crew Agents, APIs & Stories)

### Stage 1 — Logged-Out Discovery, Waitlist, Legal & Demo Playground

| Step | Auth | Route(s) | Acting Agent(s) | Key Backend Endpoints | Stories |
|---|---|---|---|---|---|
| Marketing landing & try-a-prompt | Logged out | `/` (`nomi.build`), `/welcome` | **None** (stashes `?q=` into `/sign-in?redirect_to=/chat/new?q=…`) | `GET /api/waitlist/status`, `GET /api/showcase` | [`AUTH-01`](flows/AUTH-01-welcome.md) |
| Join pre-launch waitlist & verify email | Logged out | `/(public)/waitlist`, `/(public)/waitlist/joined`, `/(public)/waitlist/verify/[token]` | **None** (deterministic verification & launch `.ics`) | `POST /api/waitlist`, `POST /api/waitlist/verify`, `GET /api/waitlist/status` | [`MARKET-01`](flows/MARKET-01-join-the-waitlist.md) |
| Read manifesto as an interactive book | Logged out | `/(public)/manifesto` | **None** | `GET /api/waitlist/status` | [`MARKET-02`](flows/MARKET-02-read-the-manifesto.md) |
| Closed-beta thank-you letter & data export | Signed in (beta gated) | `/(public)/beta-closed` | **None** (crew off; export works deterministically) | `GET /api/platform/access`, `GET|POST /api/account/export` | [`MARKET-03`](flows/MARKET-03-beta-closed-letter.md) |
| No-login demo app builder | Logged out (ephemeral token cap) | `/(play)/play` | **Rena** (scoping) → **Koda** (builds & publishes temporary demo app) | `GET /api/playground/status`, `POST /api/playground/session`, `POST /api/projects`, `POST /api/projects/:id/deploy/publish` | [`MARKET-04`](flows/MARKET-04-try-the-demo.md) |
| Public legal versions & 1-click email unsubscribe | Logged out | `/legal`, `/legal/[doc]`, `/legal/[doc]/v/[version]`, `/unsubscribe/[token]` | **None** | `GET /api/legal/documents/**`, `POST /api/email/unsubscribe` | [`AUTH-08`](flows/AUTH-08-read-legal-and-unsubscribe.md) |
| Read-only shared chat link & abuse report | Logged out or in | `/shared/[token]` | **None** (renders frozen messages & crew-made files) | `GET /api/shared/:token`, `POST /api/shared/:token/report` | [`CHAT-08`](flows/CHAT-08-share-a-chat.md) |
| Scheduled maintenance & recovery screens | Any | `/maintenance`, `+error.svelte` | **None** | `GET /api/maintenance` | [`SYS-01`](flows/SYS-01-recovery-screens.md) |

### Stage 2 — Sign-Up, Sign-In, Invites & First-Run Onboarding

| Step | Auth | Route(s) | Acting Agent(s) | Key Backend Endpoints | Stories |
|---|---|---|---|---|---|
| Create account (Google OAuth or 6-digit email OTP) & legal consent | Logged out → in | `/(auth)/register`, `/(auth)/verify`, `/auth/google/**` | **None** | `POST /api/auth/start`, `GET /api/auth/challenge/:id`, `POST /api/auth/verify`, `POST /api/auth/resend`, `POST /api/legal/accept` | [`AUTH-02`](flows/AUTH-02-register-and-verify.md), [`AUTH-07`](flows/AUTH-07-legal-consent.md) |
| Returning sign-in (OTP, Google, or password) | Logged out → in | `/(auth)/sign-in` | **None** | `POST /api/auth/login`, `POST /api/auth/start`, `GET /api/auth/google/available` | [`AUTH-03`](flows/AUTH-03-sign-in.md) |
| Password reset request & token verification | Logged out | `/(auth)/forgot-password`, `/(auth)/reset-password` | **None** | `POST /api/auth/forgot`, `GET /api/auth/reset/:token`, `POST /api/auth/reset` | [`AUTH-04`](flows/AUTH-04-reset-password.md) |
| Workspace or project invite gate & acceptance | Logged out → in | `/(auth)/invite/[code]` | **None** | `GET /api/invites/:code`, `POST /api/invites/:code/accept` | [`AUTH-05`](flows/AUTH-05-accept-invite.md) |
| First-run 5-step onboarding (`consent → name → role → business → heard → finish`) | Logged in | `/(auth)/first-run`, `/legal-consent` | **None runs live**, **seeds profile memory** (`PUT /api/memory/profile`) inherited by **all crew agents** on Turn 1 | `GET|PUT /api/onboarding`, `POST /api/onboarding/complete`, `PUT /api/profile`, `PATCH /api/orgs/:id`, `PUT /api/memory/profile`, `GET /api/plans` | [`AUTH-06`](flows/AUTH-06-first-run.md), [`AUTH-07`](flows/AUTH-07-legal-consent.md) |

### Stage 3 — Home, Crew Directory, Command Palette & Custom Crew

| Step | Auth | Route(s) | Acting Agent(s) | Key Backend Endpoints | Stories |
|---|---|---|---|---|---|
| Home composer, `@` crew summon, Today strip & showcase remix | Logged in | `/(app)` (`/`), `/(app)/projects/[id]` | **Nomi** (default router) or `@Mentioned` crew; build prompts auto-create project via **Nomi** → **Rena**; showcase remix clones directly into **Koda**'s Build Workspace | `GET /api/home`, `GET /api/agents`, `GET /api/showcase`, `POST /api/sessions`, `POST /api/showcase/:id/remix` | [`HOME-01`](flows/HOME-01-home-composer.md), [`HOME-06`](flows/HOME-06-explore-and-remix.md) |
| Direct 1:1 crew DMs & multi-crew group directory | Logged in | `/(app)/chats` | **All enabled crew** (`Nomi`, `Rena`, `Sora`, `Koda`, `Iris`, `Dana`, `Kala`, `Maya`, `Tara`, `Raga`, custom) | `GET /api/agents`, `GET /api/sessions`, `POST /api/sessions` | [`HOME-02`](flows/HOME-02-crew-list.md) |
| Global `⌘K` command palette jump & search | Logged in | `/(app)` (all app pages) | **None** (deterministic instant navigation & search) | `GET /api/search` | [`HOME-03`](flows/HOME-03-command-palette.md) |
| Switch between personal and client/team workspaces | Logged in | `/(app)`, `/(app)/settings/workspaces` | Scopes active org memory, projects, and billing for **all crew** | `GET /api/orgs`, `PUT /api/auth/active-org`, `PUT /api/preferences/project-org` | [`HOME-04`](flows/HOME-04-switch-workspace.md) |
| Create, remix & tune custom crew members (soul, look, skills) | Logged in | `/(app)/chats`, `/(app)/settings/crew` | **Custom dynamic agent** (`dynamic_agents` remixing `base_agent_type` + `ToolCatalog`) | `POST /api/agents`, `PUT|DELETE /api/agents/:type`, `GET|PUT /api/agents/:type/{soul,permissions,skills}` | [`HOME-05`](flows/HOME-05-custom-crew.md) |

### Stage 4 — Chat, Planning, Approvals, Specialist Cards & Inbox

| Step | Auth | Route(s) | Acting Agent(s) | Key Backend Endpoints | Stories |
|---|---|---|---|---|---|
| Send message, watch live thinking timeline, or stop run | Logged in | `/(app)/chat/new`, `/(app)/chat/[id]` | routed specialist or **Nomi**; `"stop"` invokes **Supervisor** | `GET|POST /api/sessions/:id/messages`, `GET /api/sessions/:id/ws` | [`CHAT-01`](flows/CHAT-01-send-and-watch.md) |
| Clarify requirements & approve structured plan before execution | Logged in | `/(app)/chat/[id]` | **Rena** (`ask_user` → `Stage::PlanReview` → `Run Plan` → delegates to **Sora** / **Koda**) | `GET /api/sessions/:id/agent-plans/:asid`, `POST /api/sessions/:id/agent-plans/:asid/run` | [`CHAT-02`](flows/CHAT-02-approve-a-plan.md) |
| Formatted prose, syntax-highlighted code, tables & citations | Logged in | `/(app)/chat/[id]` | Any responding crew member | `GET /api/sessions/:id/messages` | [`CHAT-03`](flows/CHAT-03-text-responses.md) |
| Upload PDFs/images/sheets or record voice notes | Logged in | `/(app)/chat/[id]` | **Maya** (non-project file/voice extraction) or active project agent | `POST /api/attachments`, `POST /voice/*` | [`CHAT-04`](flows/CHAT-04-files-and-voice.md) |
| Edit prompt, copy, rate, or regenerate with another model | Logged in | `/(app)/chat/[id]` | Re-runs turn on selected LLM model with active agent | `PUT /api/sessions/:id/model`, `PUT /api/sessions/:id/thinking` | [`CHAT-05`](flows/CHAT-05-message-actions.md) |
| Multi-crew group threads, handoffs & weak-connection recovery | Logged in | `/(app)/chat/[id]` | Sequential `delegate_to_agent` turns (**Dana** → **Koda**, etc.) + `crew_board` | `GET /api/sessions/:id/messages`, `GET /api/sessions/:id/agent-status` | [`CHAT-06`](flows/CHAT-06-long-threads.md), [`CHAT-07`](flows/CHAT-07-weak-connection.md), [`CHAT-11`](flows/CHAT-11-honest-failures.md) |
| Specialist cards, downloadable artifacts & public chat sharing | Logged in | `/(app)/chat/[id]`, `/shared/[token]` | **Dana** (cashbook), **Tara** (Workspace), **Raga** (Hevy), **Kala** (reminders), **Maya**/**Sora**/**Koda** (artifacts) | `POST /api/sessions/:id/shares`, `GET /api/shared/:token` | [`CHAT-08`](flows/CHAT-08-share-a-chat.md), [`CHAT-09`](flows/CHAT-09-specialist-cards.md), [`CHAT-10`](flows/CHAT-10-artifact-responses.md) |
| Central Inbox for tool approvals, reminders & notification channels | Logged in | `/(app)/inbox`, `/(app)/settings/notifications` | **Tara** / **Sora** / **Iris** (`awaiting_approval` pause/resume), **Kala** (reminders), **Nomi** (wakeup notifications) | `GET /api/notifications`, `PUT /api/sessions/:id/messages/:mid/approval`, `GET|POST /api/reminders`, `GET|PUT /api/notifications/settings` | [`INBOX-01`](flows/INBOX-01-approvals-and-reminders.md), [`INBOX-02`](flows/INBOX-02-notifications.md) |

### Stage 5 — Apps Hub, Build Workspace & Design/Media Studios

| Step | Auth | Route(s) | Acting Agent(s) | Key Backend Endpoints | Stories |
|---|---|---|---|---|---|
| Browse, filter, create new app (Web / Deck / Video) or import GitHub repo | Logged in | `/(app)/projects` | **Rena** (new app brief), **Sora** (new Deck/Video), **Koda** (scans imported GitHub repo before changing code) | `GET|POST /api/projects`, `POST /api/projects/:id/import/{github,url,files}` | [`APPS-01`](flows/APPS-01-apps-list.md), [`APPS-02`](flows/APPS-02-create-or-import.md) |
| Rename, move across workspaces, transfer ownership, or delete app | Logged in | `/(app)/projects` | **None** (typed confirmation & recipient transfer handshake) | `PATCH|DELETE /api/projects/:id`, `POST /api/projects/:id/transfer` | [`APPS-03`](flows/APPS-03-manage-an-app.md) |
| Compare 3 visual directions, swap palettes & hand off to Koda | Logged in | `/(app)/chat/[id]/design` | **Sora** (crafts 3 artboards) → atomic 0-LLM `design-system.json` handoff to **Koda** | `GET /api/sessions/:id/design`, `POST /api/sessions/:id/design/{swap-palette,feedback,select-and-build}` | [`BUILD-02`](flows/BUILD-02-design-with-sora.md) |
| Presentation Deck Studio & Video Studio | Logged in | `/(app)/projects/[id]` (`kind: presentation \| video`) | **Sora** (end-to-end slide-by-slide and scene-by-scene creation & targeted edits) | `GET /api/sessions/:id/design`, `GET /api/sessions/:id/design/versions/:v/export` | [`BUILD-03`](flows/BUILD-03-deck-studio.md), [`BUILD-04`](flows/BUILD-04-video-studio.md) |
| Split chat + live app preview, file tree, code viewer & live console | Logged in | `/(app)/projects/[id]` (`kind: web`) | **Koda** (writes files, provisions Relay, runs Boat/Nirvana sandbox or WebContainer, produces `vN` milestones) | `GET /api/projects/:id`, `GET|PUT /api/projects/:id/files/*`, `GET|POST /api/projects/:id/sandbox/{start,stop,logs}` | [`BUILD-01`](flows/BUILD-01-build-workspace.md), [`BUILD-05`](flows/BUILD-05-code-and-console.md) |
| Database tables, SQL inspector, Relay services, secrets & runtime health | Logged in | `/(app)/projects/[id]` | **Iris** (read-only logs/tables after `request_access` approval, plus shared dev database auto-config) → delegates code/schema fixes to **Koda** | `GET /api/projects/:id/database/tables`, `POST /api/projects/:id/database/query`, `POST /api/projects/:id/database/autoconfig`, `GET|PUT /api/projects/:id/secrets/:name`, `GET /api/projects/:id/deploy/{metrics,usage,logs}` | [`BUILD-06`](flows/BUILD-06-data-and-ops.md), [`APPS-04`](flows/APPS-04-usage-and-issues.md) |
| Multiplayer presence, live cursors, teammate follow & prompt turn queue | Logged in | `/(app)/projects/[id]` | **Koda** executes queued multiplayer prompts sequentially (`turn_queue`) so teammates never overwrite files | `GET|POST /api/projects/:id/presence`, `POST /api/projects/:id/{cursor,typing}`, `GET|POST|DELETE /api/sessions/:id/queue/**` | [`BUILD-08`](flows/BUILD-08-presence-and-cursors.md), [`BUILD-09`](flows/BUILD-09-turn-queue-and-requests.md) |

### Stage 6 — Deploy / Publish, Custom Domains & Zero-Rebuild Rollback

| Step | Auth | Route(s) | Acting Agent(s) | Key Backend Endpoints | Stories |
|---|---|---|---|---|---|
| Request or approve publish (team governance) | Logged in | `/(app)/projects/[id]` | Non-admin builders submit `publish_requests`; project owner/admin approves | `GET|POST /api/projects/:id/deploy/requests[/:req_id]` | [`BUILD-09`](flows/BUILD-09-turn-queue-and-requests.md) |
| Publish live (`*.apps.nomi.build` + custom domain) & 1-click rollback | Logged in | `/(app)/projects/[id]` | Triggered via UI **or** in chat by **Rena** / **Koda** (`publish_project`); failed deploys offer `"Ask Koda to fix"` (**Koda** / **Iris**). Stateless/Relay → **Cloudflare Workers for Platforms** (with automatic **Shipyard** integration fallback when build runners are unavailable); stateful SQLite/PG → **Shipyard** | `GET /api/projects/:id/deploy`, `POST /api/projects/:id/deploy/publish`, `POST /api/projects/:id/deploy/publishes/:pid/rollback`, `GET|POST /api/projects/:id/domains/**` | [`BUILD-07`](flows/BUILD-07-publish-and-export.md) |

### Stage 7 — Code Export, Account Data Portability & Offboarding

| Step | Auth | Route(s) | Acting Agent(s) | Key Backend Endpoints | Stories |
|---|---|---|---|---|---|
| Export full app source (`.zip`), push to GitHub repo, or dump `.sql` | Logged in | `/(app)/projects/[id]`, `/(app)/settings/connections` | **None** (deterministic streaming `.zip`, GitHub REST commit via connected OAuth/PAT, `.sql` dump, secret names listed without values) | `GET /api/projects/:id/export`, `GET /api/projects/:id/export/zip`, `POST /api/projects/:id/export/github`, `GET /api/projects/:id/database/dump` | [`BUILD-07`](flows/BUILD-07-publish-and-export.md), [`SET-04`](flows/SET-04-connections.md) |
| Profile, theme/locale, BYOK models, memory editor, Gen UI & Rp billing | Logged in | `/(app)/settings`, `/(app)/settings/{profile,general,models,memory,connections,plan,gen-ui}` | **Personality** sub-agent (when tuning/rolling back Nomi's tone in `SET-03`); active Gen UI catalog injected into **all crew** prompts (`SET-07`) | `GET|PUT /api/profile`, `GET|PUT /api/preferences`, `GET|POST /api/llm/connections`, `GET|PUT|DELETE /api/memory/**`, `GET /api/usage`, `GET /api/plans`, `GET|POST /api/gen-ui-sources` | [`SET-01`](flows/SET-01-profile-and-preferences.md)..[`SET-05`](flows/SET-05-plan-and-billing.md), [`SET-07`](flows/SET-07-gen-ui-source.md) |
| Workspace governance, UU PDP full account export (`nomi-data.zip`), 30-day grace deletion & sign-out | Logged in → out | `/(app)/settings/workspaces/[id]`, `/(app)/settings/legal`, `/sign-out` | **None** (`export_worker.rs` packages archive asynchronously; `account_erasure.rs` purges after 30-day restorable grace) | `GET|PATCH /api/orgs/:id`, `GET|POST /api/account/export[/download]`, `POST /api/account/delete/code`, `DELETE /api/account`, `POST /api/auth/logout` | [`SET-06`](flows/SET-06-workspace-data-and-account.md), [`AUTH-07`](flows/AUTH-07-legal-consent.md) |
