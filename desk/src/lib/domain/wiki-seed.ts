import type { WikiAudience, WikiSpace } from './types';

export type WikiSeedChapter = {
	slug: string;
	space: WikiSpace;
	audience: WikiAudience;
	title: string;
	summary: string;
	brainTab: string;
	position: number;
	body: string;
};

export const WIKI_SEED_CHAPTERS: WikiSeedChapter[] = [
	{
		slug: 'welcome-to-nomi',
		space: 'company',
		audience: 'everyone',
		title: 'Welcome to Nomi',
		summary: 'What Nomi builds, who we serve across Indonesia, and how our public and internal surfaces fit together.',
		brainTab: 'overview',
		position: 1,
		body: `# Welcome to Nomi

Nomi (**nomi.build**) is an AI agent-crew app builder. Instead of switching between separate chatbots, code editors, databases, and hosting dashboards, a user talks to a small crew of specialist agents inside one continuous chat thread. That crew plans, designs, builds, and deploys a real working application with a pre-provisioned backend.

> [!IMPORTANT]
> **Core promise:** A serious tool, and your work belongs to you. Ownership, portability, and zero surprises. Users can export their full repository and leave at any time.

## Who we build for

We design first for **Indonesian builders, freelancers, UMKM owners, and non-coders**, while keeping the speed and rigor expected by people who already use Cursor or Claude Code. Our positioning sits closer to **Linear, Vercel, and Railway** than to playful AI toys.

- Bilingual product experience in **English** and **Bahasa Indonesia**
- Realistic local context across every surface (\`Rp 249.000\`, \`26 Jul 2026\`, local payment gateways)
- Honest cost, duration, and status visibility before expensive actions run

## How Nomi's surfaces connect

| Host | Who uses it | Purpose |
|---|---|---|
| \`nomi.build\` | Public visitors | Marketing landing page and legal documents (\`/welcome\`, \`/legal/*\`) |
| \`app.nomi.build\` | Nomi users | Main workspace for chats, crew, projects, billing, and settings |
| \`portal.nomi.build\` | \`@nomi.build\` team | Internal portal for GTM calendar, Plan, Branches, Releases, Source Brain, and Wiki |
| \`api.nomi.build\` | Web & native apps | Rust/Axum platform API and real-time WebSocket stream |
| \`*.apps.nomi.build\` | End users of built apps | Live web applications created and deployed by Nomi |

## How Wiki and Source Brain work together

- **Wiki (\`/wiki\`)** is this structured, GitBook-style handbook for deep reading by both non-technical and technical teammates. Founders and granted editors can edit chapters directly in the browser with full revision history.
- **Source Brain (\`/brain\`)** is the fast-lookup reference dashboard and machine-readable feed (\`/api/brain/llms-full.txt\`, \`/api/brain/context.json\`) that keeps AI agents and teammates synced with live Desk data.`,
	},
	{
		slug: 'meet-the-crew',
		space: 'company',
		audience: 'non-technical',
		title: 'Meet the Nomi Crew',
		summary: 'A plain-language guide to all 12 built-in crew agents, custom crew, and when user approval is required.',
		brainTab: 'crew',
		position: 2,
		body: `# Meet the Nomi Crew

Every user starts with a crew of **12 built-in specialist agents**. Each member has a clear job, a dedicated color, and strict boundaries so nothing surprises the user.

## Core orchestration

- **Nomi (\`chitchat\`)** — The default conversation partner. Remembers long-term preferences and facts, manages personal voice, routes requests to specialists, and helps create custom crew members.
- **Supervisor (\`supervisor\`)** — Coordinates multi-agent activity behind the scenes, announces handoffs, and stops running agents when a user hits stop.

## App builders

- **Rena (\`planning\`)** — Turns a user's idea into a clear project plan, creates the project workspace (\`sveltekit\`, \`react\`, \`vue\`, \`astro\`, or \`static\`), and writes the design brief. Plans stay in draft until the user clicks **Run plan**.
- **Sora (\`design\`)** — Our visual designer. Proposes design directions, renders interactive UI previews, creates versioned handoff packages for Koda, and reviews finished builds for visual parity. Sora also builds presentation decks and HTML videos exported to **PDF, PPTX, and MP4**.
- **Koda (\`coding\`)** — Our background full-stack engineer. Writes code, database migrations, and server functions, runs commands in isolated sandboxes, and asks for user approval before publishing an app live.
- **Iris (\`inspector\`)** — Read-only live app and database inspector. Iris is **blind by default**: she sees table shapes and counts while keeping raw logs and rows hidden until a project admin explicitly grants access.

## Everyday specialists

- **Maya (\`files\`)** — Entry point whenever a message includes PDFs, spreadsheets, images, audio, or video. Summarizes files and passes attachment references to the right specialist.
- **Dana (\`money\`)** — Personal finance and monthly budget tracker. Records transactions and summarizes spending, but never moves or transfers real money.
- **Kala (\`reminders\`)** — Timezone-aware reminders manager that respects user quiet hours and fires on schedule without extra LLM calls.
- **Tara (\`workspace\`)** — Connects to the user's Google Workspace (Gmail, Calendar, Drive, Docs, Sheets). Always asks approval before sending an email or adding a calendar event.
- **Raga (\`health\`)** — Connects to Hevy workout data (routines, workout history, body measurements) using the user's encrypted API key.
- **Personality (\`personality\`)** — Adjusts how Nomi speaks globally or per chat, with full version history and instant rollback.

## Personal and dynamic crew

Users can create up to **20 personal crew members** with custom \`soul.md\` instructions, private \`agent_records\` storage, on-demand \`SKILL.md\` playbooks, and per-tool permissions (\`allow\`, \`ask\`, or \`never\`).`,
	},
	{
		slug: 'brand-voice-and-stealth-rules',
		space: 'company',
		audience: 'non-technical',
		title: 'Brand Voice, Copy & Stealth Naming Rules',
		summary: 'How Nomi writes for users, realistic Indonesian copy standards, and the mandatory external naming rule.',
		brainTab: 'overview',
		position: 3,
		body: `# Brand Voice, Copy & Stealth Naming Rules

Nomi sounds like a capable partner sitting next to you: calm, specific, and direct. Never cute, never vague, and never hype-driven.

## Writing principles

1. **Name the real action and target** — Write \`"Koda is building"\`, \`"deploy #2"\`, or \`"Reading bca-sep-2026.pdf · page 4 of 12"\`.
2. **Sentence case everywhere** — Capitalize only the first word and proper nouns. Reserve uppercase solely for small mono section labels.
3. **Quote the real error and offer the next step** — Never swallow why an action failed or invent a cost when something breaks.
4. **Use realistic Indonesian context** — \`Rp 249.000\`, \`26 Jul 2026\`, Budi Santoso, Siti Rahayu. Never leave unfinished drafts or Latin filler copy.

### Banned words in product and marketing copy

Never ship \`magic\`, \`magical\`, \`effortless\`, \`AI-powered\`, or sparkle clichés in UI labels, landing pages, or release notes.

## External stealth naming rule

> [!WARNING]
> **Mandatory rule from \`docs/legal/FACTS.md\`:** Public websites, legal pages, help copy, and marketing posts must **never** name our internal infrastructure vendors or internal hosts.

| Internal name (Portal & Eng only) | Public / Legal wording to use outside |
|---|---|
| \`Shipyard\` | *"our app-hosting infrastructure"* / *"infrastruktur hosting aplikasi kami"* |
| \`boat.dev\` | *"the code-execution environment"* / *"lingkungan eksekusi kode"* |
| \`Relay\` | *"built-in app database and backend services"* |
| \`trian.space\` | Never reference externally; use \`nomi.build\` domains |

Inside \`portal.nomi.build\` (here in Wiki, Source Brain, and Desk), we document real names so engineers and operators stay aligned. Keep that boundary strict whenever drafting public content.`,
	},
	{
		slug: 'content-and-daily-cadence',
		space: 'gtm',
		audience: 'non-technical',
		title: 'Content Calendar, Rotation & Daily Habits',
		summary: 'Weekly @nomibuild rotation, founder content targets, DM goals, and using Ask Nomi inside Desk.',
		brainTab: 'roadmap',
		position: 1,
		body: `# Content Calendar, Rotation & Daily Habits

Nomi Desk (\`portal.nomi.build\`) keeps our entire GTM cadence visible in one place so every founder and content teammate knows what is due this week.

## The \`@nomibuild\` team rotation

Slots fill automatically five weeks ahead on the shared [Calendar](/calendar) across four weekly windows:

- **Tuesday:** \`17.00–20.00\`
- **Thursday:** \`17.00–20.00\`
- **Saturday:** \`09.00–12.00\`
- **Sunday:** \`11.00–14.00\`

The rotation cycles through active team members in the order configured on [Channels](/channels). Deleting a scheduled slot keeps it deleted permanently, and unclaimed future slots automatically reflow if the rotation order changes.

## Founder weekly scorecard

Tracked in [My week](/week) and the founder board on [Home](/):

- **3 short-form reels** per week on personal IG / TikTok
- **3 X posts or threads** per week (tech, design, build-in-public insights, and sharing Nomi wins)
- **10 DMs per day** on X to build real connections with builders and early trial founders

## Using Ask Nomi inside Desk

Press \`⌘K\` (or click **Ask Nomi** in the sidebar) to ask Nomi in plain words to plan slots, draft Reel scripts, turn open Ideas into scheduled Posts, or review Launch Plan status.

- Nomi writes in the shared **team voice** edited on [Channels](/channels).
- Every agent action is logged with token usage and direct links to what changed.
- As a safety rail, Ask Nomi never deletes rows, marks posts as posted, alters stats, or touches team accounts or budget lines.`,
	},
	{
		slug: 'releases-for-non-engineers',
		space: 'gtm',
		audience: 'non-technical',
		title: 'How Releases & Approvals Work',
		summary: 'How Desk Branches and Releases ship updates safely to staging and production without touching a terminal.',
		brainTab: 'playbook',
		position: 2,
		body: `# How Releases & Approvals Work

All platform and native app releases are governed directly in [Branches](/branches) and [Releases](/releases) inside \`portal.nomi.build\` — never by hand on a server.

## Staging vs Production

1. **Staging (\`staging/<version>\`)** — Every pull request merges here first. Publishing a staging tag (\`vX.Y.Z-stagingN\`) requires **zero approvals** and deploys straight to our staging environment for verification.
2. **Production (\`release/<version>\`)** — Cut from staging once a candidate is verified. Publishing a production tag (\`vX.Y.Z\`) rolls out live to \`nomi.build\` and \`app.nomi.build\`.

## Production approval rules

- **Two approvals required** from teammates other than the release creator, pinned to the **exact commit SHA**.
- When someone other than the founder creates a production release, **one approval must come from the Founder or CTO**, and the other from a co-founder.
- **Founder or CTO direct publish:** The Founder or CTO can publish any production release directly without waiting for extra approvals.
- **Moved commit safety:** If new commits land on the branch after approvals were collected, publishing stays locked until someone clicks **Use latest commit**, which clears stale approvals so everyone signs off on the exact code shipping.

## Native app releases

Switching the toggle on [Releases](/releases) to **Native app** creates \`native-vX.Y.Z-stagingN\` or \`native-vX.Y.Z\` tags. You can choose **Release** or **Debug** build types to generate Android (\`.apk\` and \`.aab\`), iOS (\`.ipa\`), macOS (\`.dmg\`), Linux (\`.deb\`), and Windows (\`.msi\`) artifacts attached directly to the release.`,
	},
	{
		slug: 'legal-privacy-and-compliance',
		space: 'gtm',
		audience: 'non-technical',
		title: 'Legal, Privacy & Compliance Basics',
		summary: 'Legal operator details, user data ownership, encryption standards, and Indonesian PSE obligations.',
		brainTab: 'overview',
		position: 3,
		body: `# Legal, Privacy & Compliance Basics

Every public promise Nomi makes must match our real implementation and \`docs/legal/FACTS.md\`.

## Legal operator identity

- **Entity:** PT Gak Kemahalan Gak Kemurahan
- **NIB:** \`2906260084705\`
- **Address:** Jl. Satria II No. 148, Grogol, Jakarta Barat 11460
- **Privacy, PDP officer, and complaints email:** \`legal@nomi.build\`
- **Minimum user age:** 18 years old

## Data ownership and privacy guarantees

- **No AI model training on user data:** User chats and memory are **not** used to train AI models.
- **User control over memory:** Users can inspect, edit, delete, and export their memories as JSON at any time.
- **Encryption:** OAuth tokens (Google, GitHub), BYOK provider keys, Hevy keys, and project secrets are encrypted at rest with **AES-256-GCM**. Passwords are hashed with **Argon2**.
- **Object storage:** Uploaded attachments and project artifacts reside in **Biznet NEO Object Storage** (West Java, Indonesia).
- **Payments:** Processed via **Xendit** or **DOKU** hosted checkout pages; Nomi never stores raw payment card numbers.

## Content governance & open legal items

Users own the apps and content they build while granting Nomi the license needed to host and serve them. Shared chat links have a public report flow, and published apps can be taken down for illegal content under Indonesian **Permenkominfo 5/2020** obligations.

> [!NOTE]
> Whenever shipping legal document updates to production, confirm open items in \`docs/legal/FACTS.md\` (such as final refund window wording and SMTP provider naming) with Mario and Trian first.`,
	},
	{
		slug: 'ux-gated-pipeline',
		space: 'design',
		audience: 'everyone',
		title: 'The UX-Gated Pipeline (/ship)',
		summary: 'How Nomi prevents half-baked UI from shipping using Nomi.pen, three specialist agents, and three quality gates.',
		brainTab: 'design',
		position: 1,
		body: `# The UX-Gated Pipeline (\`/ship\`)

No user-facing change in Nomi ships without passing through **three specialist agents** and **three verification gates**.

## Source of truth order

1. \`Nomi.pen\` (accessed only via the Pencil MCP server — never inspect \`.pen\` files as raw text)
2. \`docs/ux/flow-registry.md\` — Tracks all 29 flows, desktop/mobile × dark/light frame IDs, and status
3. \`docs/ux/work/<slug>/40-ux-contract.md\` — Verified UX contract for active work
4. \`CLAUDE.md\` and \`.claude/skills/nomi-ux-rules/SKILL.md\`

> [!TIP]
> If product code and \`Nomi.pen\` ever disagree, **\`Nomi.pen\` wins**, unless an explicit UX verdict in \`docs/ux/work/\` overrides it.

## The three gates

1. **Gate 1 (\`ux-lead\`):** Reviews the product brief against \`Nomi.pen\` across **Product, Business, and Tech** lenses. Produces \`10-ux-review.md\` and a \`UXP-<nnn>\` proposal if frames have gaps.
2. **Design (\`pen-designer\`):** Designs accepted proposals inside \`Nomi.pen\` across all four variants (desktop/mobile × dark/light) using existing token variables.
3. **Gate 2 (\`ux-lead\`):** Verifies the updated pen frames and marks \`40-ux-contract.md\` as \`status: verified\`. Only then does \`.claude/hooks/require-ux-contract.sh\` allow UI code edits.
4. **Build (\`ui-engineer\`):** Builds strictly what the verified contract specifies — never inventing copy, states, or flow steps.
5. **Gate 3 (\`ux-lead\`):** Inspects the live build in a real browser against the pen frames before merging.

## Five states required on every surface

Every screen and component ships all five states together: **empty**, **loading**, **error**, **populated**, and **mobile (\`390px\`)**, checked in both **dark** and **light** themes.`,
	},
	{
		slug: 'design-language',
		space: 'design',
		audience: 'everyone',
		title: 'Design Language: An Instrument, Not a Toy',
		summary: 'Visual hierarchy, color discipline, Geist typography, borders over shadows, and honest UI states.',
		brainTab: 'design',
		position: 2,
		body: `# Design Language: An Instrument, Not a Toy

Nomi's visual system (\`frontend-new/src/lib/ds/tokens/tokens.css\`, shared directly by Desk and Source Brain) is built to feel calm, dense, and precise — a dependable tool for people's work, code, and money.

## Five visual rules

- **Neutral surfaces carry hierarchy:** Never pure \`#000\` or \`#FFF\`. Light mode uses warm paper surfaces (\`#F6F6F4\`, \`#FCFCFB\`); dark mode uses deep charcoal (\`#0A0A0B\`, \`#111113\`).
- **One accent under 10%:** Mint (\`#1E9A58\` light / \`#7BE3A4\` dark) highlights only the primary action, live status dot, or active choice. Inside panels, secondary primary actions use **inverse** fills so Mint stays rare.
- **Crew colors belong strictly to crew surfaces:** Each of the 12 crew members owns one hue (\`--crew-<name>\`), used only on their badges, cards, and activity — never for generic buttons or page backgrounds.
- **Borders over shadows:** Structure comes from crisp \`1px\` borders (\`--nm-border\`). Elevation shadows exist only on truly floating layers (dialogs, menus, toasts).
- **Geist + Geist Mono:** **Geist** for UI and human prose; **Geist Mono** for machine output (paths, IDs, URLs, tokens, costs, timestamps, versions, keyboard shortcuts).

## Honest interaction rules

- **No fake progress bars:** Show real tool names, real targets, and elapsed time (\`"Deploying · 00:14"\`).
- **Accessibility by default:** Semantic landmarks, \`radiogroup\`/\`tablist\`/\`dialog\` roles, visible focus rings, \`44px\` coarse touch targets on phones, and \`motion-reduce\` support.`,
	},
	{
		slug: 'system-architecture',
		space: 'engineering',
		audience: 'technical',
		title: 'System Architecture Deep Dive',
		summary: 'End-to-end technical map of Nomi’s 5 monorepo workspaces, 48 backend crates, Relay BaaS, and real-time turn loop.',
		brainTab: 'architecture',
		position: 1,
		body: `# System Architecture Deep Dive

Nomi runs as a modular monorepo with five core workspaces deploying onto **Shipyard** (plus GitHub Releases for native binaries and npm for the Relay SDK/CLI).

## Workspace breakdown

### 1. \`backend/\` (Rust 1.99.1 · Axum 0.7 · SQLx 0.7 · Postgres 16 + pgvector)

- **48 Cargo crates** under \`backend/crates/*\`. Rust is pinned to \`1.99.1\` due to \`sqlx 0.7.4\` compatibility.
- **Server & Worker split:** \`nomi-app\` builds both \`nomi-orchestrator\` (API + optional inline workers) and standalone \`worker\`. \`nomi-server\` holds Axum routes; \`nomi-worker\` runs 14 background loops via \`spawn_all\`.
- **Modular crew & tools:** 12 built-in agent crates + \`nomi-agent-core\` (\`engine.rs\`) + \`nomi-tool\` + 12 \`nomi-tools-*\` crates + \`nomi-skills\` (\`SKILL.md\` parser).
- **Rendering & Sandboxes:** \`nomi-render\` exports Sora decks (PDF, pure-Rust OOXML PPTX) and HTML videos (MP4) via on-demand headless Chromium + \`ffmpeg\`. \`nomi-sandbox\` supports \`BoatProvider\` (\`boat.dev\`) and \`NirvanaProvider\` (\`api.nirvanalabs.io/v1\`).

### 2. \`frontend-new/\` & \`frontend/\` (SvelteKit 2 · Svelte 5 · Tailwind v4)

- \`frontend/\` is the legacy Material 3 Expressive app (\`:5173\`); \`frontend-new/\` is the ground-up \`Nomi.pen\` 1:1 rebuild (\`:5175\`). Both run against the same backend API until cutover.
- Node \`server.js\` wraps \`adapter-node\` with a WebSocket relay (\`/api/realtime/ws\`), streaming upload proxy, and site beacon proxy.

### 3. \`relay/\` (Nomi Relay BaaS)

- **6 Rust crates** (\`relay-core\`, \`relay-control\`, \`relay-gateway\`, \`relay-migrate\`, \`relay-auth\`, \`relay-server\`) + **PostgREST** + **Deno 2.3.3 \`functions-runtime\`** + npm packages \`nomi-relay\` and \`nomi-relay-cli\`.
- Paid apps receive dedicated \`dev\` and \`production\` Postgres databases on Shipyard; free apps isolate inside \`app_<project>\` schemas with strict SQL migration linting (\`relay-migrate\`).

### 4. \`desk/\` (\`portal.nomi.build\`)

- SvelteKit 2 + Svelte 5 + Postgres workspace reusing \`../frontend-new/src/lib/ds\`. Hosts GTM ops, Launch Plan, Branches, Releases, Ask Nomi, Source Brain (\`/brain\`), and this Wiki (\`/wiki\`).

### 5. \`native/\` & \`rust/crates/nomi-sdk\`

- Kotlin Multiplatform + Compose Multiplatform targeting Android, iOS, macOS, Linux, and Windows, powered by shared Rust \`nomi-sdk\` via UniFFI (SQLite WAL store, offline outbox, multiplexed WebSocket).

## Turn execution flow

\`\`\`text
POST /api/sessions/:id/messages
  -> inserts message + enqueues turn_jobs (202 Accepted)
  -> Postgres LISTEN/NOTIFY wakes nomi-worker (5s fallback)
  -> acquires session lock, routes intent, runs nomi-agent-core
  -> streams chunks & tool events over EMQX MQTT -> /api/realtime/ws
\`\`\``,
	},
	{
		slug: 'local-dev-and-ci',
		space: 'engineering',
		audience: 'technical',
		title: 'Local Development, Branching & Quality Gates',
		summary: 'Zero-to-running local commands, staging PR workflow, CI checks, and mandatory code standards.',
		brainTab: 'playbook',
		position: 2,
		body: `# Local Development, Branching & Quality Gates

Follow these steps on every fresh clone and every pull request so CI stays green on the first pass.

## Fresh clone & local dev boot

\`\`\`bash
git config core.hooksPath .githooks
cp backend/.env.example backend/.env
# Set AUTH_EMAIL_CODES=off, LLM_PROVIDER=fake, EMBEDDING_PROVIDER=fake for offline dev
set -a && source backend/.env && set +a
./scripts/dev.sh
\`\`\`

Run \`frontend-new\` or \`desk\` in a second terminal when working on those surfaces:

\`\`\`bash
cd frontend-new && npm ci && npm run dev   # http://localhost:5175 (+ /design-system)
cd desk && npm ci && npm run dev           # http://localhost:5180 (portal.nomi.build)
\`\`\`

## Branching & Pull Requests

- \`main\` is golden and always releasable. Never push directly to \`main\`, \`staging/**\`, or \`release/**\`.
- Always cut feature branches from and open PRs directly against the **newest \`staging/<version>\`** branch using [\`.github/scripts/pr-base.sh\`](https://github.com/triandamai/nomi-v2) — **never target another feature branch**.
- **Prefer a single PR:** Keep related work in **one single PR** directly into \`staging/<version>\` whenever possible rather than splitting into stacked feature-branch PRs.
- **Push = open/update PR + green CI:** When pushing a branch for review, immediately open (or update) the PR and monitor CI checks. If any CI check fails/turns red, inspect the logs, fix the root cause, and re-push until every check is green.

\`\`\`bash
git fetch origin
git switch -c feat/<slug> "origin/$(.github/scripts/pr-base.sh)"
gh pr create --base "$(.github/scripts/pr-base.sh)"
\`\`\`

## Required quality gates

| Workspace | Command / Gate |
|---|---|
| \`backend/\` | \`cargo llvm-cov --workspace\` against Postgres 16 + EMQX with crate coverage floors |
| \`frontend-new/\` | \`npm run check && npm run test:unit && npm run test:components && npm run build && npm run test:e2e\` |
| \`desk/\` | \`npm run check && DESK_TEST_DATABASE_URL=... npm test && npm run build\` + Docker build |
| \`relay/\` | \`cargo test --workspace\` + \`deno task test\` + JS workspace tests |
| Repo-wide | \`scripts/check-no-ai-attribution.sh\` + \`no-comments\` check (\`.claude/agents/comment-sicko.md\`) |`,
	},
	{
		slug: 'working-with-ai-agents',
		space: 'engineering',
		audience: 'technical',
		title: 'Working with AI Agents on Nomi',
		summary: 'How to boot coding and product agents cleanly with Source Brain, Wiki exports, PRDs, and zero-hallucination rules.',
		brainTab: 'agents',
		position: 3,
		body: `# Working with AI Agents on Nomi

Whether you are launching an Antigravity session, Claude Code, Cursor, Codex, or a background subagent, give it verified context instead of letting it guess.

## Machine-readable endpoints on \`portal.nomi.build\`

Both **Source Brain** and **Wiki** expose read-only endpoints guarded by Desk session auth or an \`Authorization: Bearer <DESK_BRAIN_TOKEN>\` header:

- \`GET /api/brain/llms.txt\` — Compact agent index and mandatory repo rules
- \`GET /api/brain/llms-full.txt\` — Full verified product, crew, architecture, UX gate, live Team & Plan, and live Wiki chapters
- \`GET /api/brain/context.json\` — Structured JSON context for subagent pipelines
- \`GET /api/wiki/export.md\` — Complete live Team Wiki exported as Markdown

\`\`\`bash
curl -H "Authorization: Bearer $DESK_BRAIN_TOKEN" https://portal.nomi.build/api/brain/llms-full.txt
\`\`\`

## Five rules for high-signal agent runs

1. **Separate discovery from execution** — Ask the agent to read \`origin/main\` (not stale local branches) and list unknowns before writing code.
2. **Never accept placeholders** — Ban unfinished markers, dummy filler text, or invented metrics. If a decision is missing, require the agent to confirm with the owner.
3. **Translate rough prompts into a spec** — Turn goals into a short PRD or contract with *Goal*, *Scope*, *Verified Constraints*, and *Definition of Done* before fanning out parallel subagents.
4. **One single PR into active staging & green CI** — Always target \`$(.github/scripts/pr-base.sh)\` (never another feature branch), prefer one single PR over stacked chains, open the PR immediately when asked to push, and fix any failing CI checks until green.
5. **Keep git clean** — Zero \`Co-Authored-By\`, \`Generated with\`, or AI session trailers in commits or PR descriptions.`,
	},
];
