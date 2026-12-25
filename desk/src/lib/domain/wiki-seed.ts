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
2. **Sentence case everywhere** — Capitalize only the first word and proper nouns. Avoid uppercase mono labels.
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

## Releasing one app on its own

A Nomi production release also updates the reference library and the design gallery. To update only one of them, pick **Refs** or **Gallery** on [Releases](/releases). Desk, Refs, and Gallery have no staging site, so they go straight to production and need the same approvals.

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
		title: 'Code-First Design Engineering Workflow',
		summary: 'Zero-to-PR playbook for designers and design engineers shipping directly in code with Nomi DS v4, deterministic lint, and the bundled design skills.',
		brainTab: 'design',
		position: 1,
		body: `# Code-First Design Engineering Workflow

Nomi retired hand-drawn \`.pen\` flow mockups so designers and design engineers ship directly in code. **Code is the single source of truth**, and **Nomi Flows (\`/flows\`)** auto-captures real Dark & Light WebP screenshots from the live \`$lib/ui/\` routes into lightweight \`.flow.json\` flow canvases.

## Source of truth order

1. \`frontend-new/src/lib/ui/\` — OKLCH \`tokens.css\`, 15 primitives, 35 product blocks, and 6 responsive shells
2. \`frontend-new/src/lib/ui/INDEX.md\` — Two-way CI-enforced component index (including when not to use each block)
3. \`http://localhost:5175/flows\`, \`/ds\` & \`/redesign\` — Screenshot-captured Flow Book (\`.flow.json\` + Dark/Light WebP captures), interactive Design System Portal, and live app preview
4. \`AGENTS.md\`, \`.claude/rules/screenshot-flows.md\` & \`docs/design-engineering-guide.md\` — Craft rules, zero-setup onboarding, and the 53 bundled skills

## Zero-to-PR in five steps

1. **Bootstrap once:** Run \`./scripts/bootstrap-designer.sh\` on a fresh clone. It wires \`.githooks\` (zero AI attribution), verifies every bundled skill, and installs \`frontend-new\` deps.
2. **Story first, then reuse:** Read the page's user story in \`docs/ux/INDEX.md\` (one \`.md\` + \`.flow.json\` pair per story in \`docs/ux/flows/\`). Check \`src/lib/ui/INDEX.md\` and \`/ds\`, then port a \`$lib/ds\` twin before creating anything new. Keep single-screen UI beside its route; promote into \`$lib/ui/\` only when a second story needs it.
3. **Build with strict layers:** \`tokens.css\` → \`primitives/\` → \`blocks/\` → \`shells/\` → \`routes/\`. Keep \`$lib/ui/\` presentational (no \`$app/*\`, \`$lib/server/*\`, or \`fetch()\`) with closed TypeScript union props.
4. **Capture flows, Lint & Visual QA:** Run \`cd frontend-new && npm run build && npm run flows:snap\` to capture fresh Dark & Light WebP screenshots into \`docs/ux/flows/captures/\`, run \`npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/\` and \`npx svelte-check --tsconfig ./tsconfig.json\`, then check Desktop (\`1280×800\`), Tablet (\`820×1180\`), and Mobile (\`390×844\` + \`320px\` reflow) in Dark & Light modes.
5. **Single staging PR:** Branch off \`origin/$(.github/scripts/pr-base.sh)\`, attach screenshots, add \`Closes KAN-XX\`, keep zero AI attribution, and watch CI green.

## User stories & Screenshot-Captured Flows (docs/ux)

Every user-facing page has a user story: \`docs/ux/INDEX.md\` lists them, pairing \`docs/ux/flows/<ID>-<slug>.md\` with a lightweight \`<ID>-<slug>.flow.json\` manifest (connected screen arrows + Dark/Light WebP screenshot paths under \`docs/ux/flows/captures/\`). Zero \`.pen\` files live under \`docs/ux/flows/\`.

- **Add one:** \`node scripts/new-user-story.mjs CHAT voice-notes "Record and send a voice note" --route "/(app)/chat/[id]"\` picks the next free id, creates both \`.md\` and starter \`.flow.json\`, and adds the index row. Ids are never reused.
- **Refresh screenshots:** \`cd frontend-new && npm run build && npm run flows:snap\` (or \`-- --story <ID>\`) launches Playwright against the built app and captures real Dark & Light WebP screenshots for \`/flows\`.
- **Status follows production:** \`proposed\` → \`designed\` (works in \`/flows\` + \`/ds\`) → \`building\` (all five states designed, PR open) → \`shipped\` (the live route uses \`$lib/ui\`, not \`$lib/ds\`, with a Playwright e2e).
- **Same PR:** a new page needs a story + \`.flow.json\`, a changed flow updates its story + screenshots via \`npm run flows:snap\`, and a promoted component names the stories that use it.
- **CI:** \`uxFlowLint.test.ts\` fails the PR if any \`.pen\` file exists in \`docs/ux/flows/\`, if a \`.flow.json\` or referenced WebP capture is missing/invalid, when a page has no story, a route or block path doesn't exist, or a status claims more than the code shows.

## Five states required on every surface

Every screen ships all five states together: **empty**, **loading**, **error**, **populated** (real Indonesian builder data), and **mobile (\`390px\` + \`320px\` reflow)** in both **dark** and **light** themes.`,
	},
	{
		slug: 'design-language',
		space: 'design',
		audience: 'everyone',
		title: 'Nomi Design System v4: Tokens, Aura & UI Blocks',
		summary: 'OKLCH tokens, Nomi emerald actions, bare Mascots, responsive shells, the not-X-use-Y rules, where a component goes, and the lint that enforces it.',
		brainTab: 'design',
		position: 2,
		body: `# Nomi Design System v4: Tokens, Aura & UI Blocks

Nomi Design System v4 (\`frontend-new/src/lib/ui/\`, browsable live at \`/ds\`) pairs a fast, minimal agentic workspace aesthetic with strict WCAG 2.2 AA craft across Desktop, Tablet, and Mobile.

## Core visual rules

- **Obsidian / Alabaster OKLCH tokens (\`--nv-*\`):** Never raw hex in component styles and never pure \`#000\` in Dark mode; Light \`--nv-surface\` is pure white (\`oklch(1 0 0)\`) with hairline borders so Aura frames stay crisp. All colors, surfaces, borders, and Aura layers come from \`src/lib/ui/tokens.css\`.
- **Nomi Emerald primary CTAs:** Use \`--nv-accent\` (\`Button variant="primary"\`) for primary actions (\`+\`, \`Ask Nomi ↑\`, \`Publish\`) — never generic black primary buttons.
- **Bare Mascots & real 16:9 thumbnails:** Render animated \`Mascot\`s bare (\`16 | 20 | 32 | 96\`) without avatar boxes. Community cards use crisp 16:9 imagery with \`1px\` translucent inset outlines (\`--nv-img-outline\`) and zero gradient overlays.
- **macOS inset stage & 3-tier responsive shells:** Desktop (\`>= 1024px\`) uses a \`54px\` Spine + \`256px\` Context Rail + rounded \`14px\` inset stage; Tablet (\`768–1023px\`) collapses the rail into a drawer; Mobile (\`320–767px\`) goes full-bleed with sticky \`52px\` topbars, safe-area \`MobileTabBar\`, bottom sheets, and a \`Chat | Preview\` build switcher.
- **Geist + Geist Mono:** **Geist** for UI and prose; **Geist Mono** with \`tabular-nums\` for paths, IDs, costs, timestamps, versions, and keyboard shortcuts.

## Honest & accessible interaction rules

- **Borderless text-shimmer thinking:** Replace orb spinners and fake progress bars with \`ThinkingTimeline\` showing real tool calls, targets, and elapsed time (guarded by \`prefers-reduced-motion\`).
- **Mobile-critical WCAG 2.2 AA:** \`2px\` \`:focus-visible\` ring (\`>= 3:1\`), \`>= 44px\` mobile touch targets, \`>= 16px\` mobile inputs, \`OtpInput\` (\`type="text" inputmode="numeric"\`, paste-friendly), validate on submit (no disabled submit buttons), and persistent \`role="status"\` toast regions.

## Not X, use Y

| Not this | Use this |
|---|---|
| Raw hex or arbitrary values (\`#10b981\`, \`w-[200px]\`) | \`--nv-*\` OKLCH tokens from \`src/lib/ui/tokens.css\` |
| A mascot inside an avatar circle or box | A bare \`Mascot\` (\`16 / 20 / 32 / 96\`) |
| A black primary button | Nomi emerald: \`Button variant="primary"\` |
| A gradient over community thumbnails | A real 16:9 image with a 1px translucent inset outline |
| An orb spinner or a fake progress bar | \`ThinkingTimeline\` with the real tool and target |
| Open \`string\` or boolean look props | Closed unions such as \`variant?: 'primary' or 'ghost'\` |
| \`class\` to restyle a primitive | A prop or variant in the primitive; \`class\` only places it |
| \`type="number"\` for codes, or blocked paste | \`OtpInput\` (\`type="text" inputmode="numeric"\`) |
| A disabled submit waiting for valid input | Validate on submit with \`aria-invalid\` and \`aria-describedby\` |
| A live region that only mounts with its message | Mount \`Toast\` once so the live region exists first |
| \`transition: all\`, \`h-screen\`, code comments | Named transition properties, \`100dvh\`, self-explaining names |

## Where a component goes

1. **Rule 0, port before you create:** look for a twin in \`$lib/ds\` first (chat alone has about 80 parts: \`Citation\`, \`Sources\`, \`Diff\`, \`CodeBlock\`, \`DataTable\`, \`Reminder\`, \`ApprovalCard\`, \`Handoff\`…) and port it with v4 tokens and props.
2. **Route-local by default:** a component used by one screen lives beside its route.
3. **\`primitives/\`:** no Nomi knowledge, needed by two or more stories (\`AvatarStack\`, \`Tooltip\`).
4. **\`blocks/\`:** a Nomi composite, presentational only (no \`$app/*\`, \`$lib/server/*\` or \`fetch()\`), needed by two or more stories (\`ChatTurn\`, \`ProjectCard\`).
5. **\`shells/\`:** app-wide frames, rare (\`AppShell\`, \`MobileTabBar\`).

Promoting means, in the same PR: name the stories that use it, add its \`INDEX.md\` line with "use X instead when…", and add a \`/ds\` specimen with every state. Components the old \`frontend/\` app copies keep their props until that app is retired (\`npm run test:twins\`).

## Lint & guards

Run before every UI push: \`cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/ && npx svelte-check --tsconfig ./tsconfig.json\`

- **\`uiSystemLint.test.ts\`:** \`INDEX.md\` lists every primitive, block and shell both ways; one-way layers; presentational only; closed unions; no raw hex, \`transition: all\` or comments; code-input and paste rules.
- **\`uxFlowLint.test.ts\`:** forbids \`.pen\` files under \`docs/ux/flows/\`; validates every \`.flow.json\` manifest and referenced WebP capture on disk; every user-facing page has a user story; stories name real routes and \`src/lib/ui\` files; each status carries its detail; a shipped story's route no longer imports \`$lib/ds\`.
- **\`design-guard.sh\`:** after each agent edit, names the page's user stories (or prints the command to add one) and warns about boundaries, raw hex and motion.`,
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

Nomi runs as a modular monorepo with five core workspaces: backend services and Relay deploy onto **Shipyard**, web frontends (\`frontend-new/\`, \`desk/\`, and the design-system \`gallery\`) deploy exclusively onto **Cloudflare Workers + Static Assets** via \`staging.yml\`, \`release.yml\`, and \`desk-release.yml\` (\`refs/\` and the \`gallery\` can also ship alone via \`refs-release.yml\` and \`gallery-release.yml\`), native binaries ship via GitHub Releases, and the Relay SDK/CLI ships to npm. Legacy \`frontend/\` is retired from CI and deployment.

## Workspace breakdown

### 1. \`backend/\` (Rust 1.99.1 · Axum 0.7 · SQLx 0.7 · Postgres 16 + pgvector)

- **48 Cargo crates** under \`backend/crates/*\`. Rust is pinned to \`1.99.1\` due to \`sqlx 0.7.4\` compatibility.
- **Server & Worker split:** \`nomi-app\` builds both \`nomi-orchestrator\` (API + optional inline workers) and standalone \`worker\`. \`nomi-server\` holds Axum routes; \`nomi-worker\` runs 14 background loops via \`spawn_all\`.
- **Modular crew & tools:** 12 built-in agent crates + \`nomi-agent-core\` (\`engine.rs\`) + \`nomi-tool\` + 12 \`nomi-tools-*\` crates + \`nomi-skills\` (\`SKILL.md\` parser).
- **Rendering & Sandboxes:** \`nomi-render\` exports Sora decks (PDF, pure-Rust OOXML PPTX) and HTML videos (MP4) via on-demand headless Chromium + \`ffmpeg\`. \`nomi-sandbox\` supports \`BoatProvider\` (\`boat.dev\`) and \`NirvanaProvider\` (\`api.nirvanalabs.io/v1\`).

### 2. \`frontend-new/\` & \`frontend/\` (SvelteKit 2 · Svelte 5 · Tailwind v4 · Cloudflare Workers)

- \`frontend/\` is the legacy Material 3 Expressive app (\`:5173\`); \`frontend-new/\` is the ground-up \`Nomi.pen\` 1:1 rebuild (\`:5175\`). Both run against the same backend API until cutover.
- Dual-target build: \`DEPLOY_TARGET=cloudflare\` (\`npm run build:cf\`) builds with \`@sveltejs/adapter-cloudflare\` + Smart Placement and wraps the generated Worker with \`frontend-new/cloudflare/proxy.js\` (edge \`WebSocketPair\` relay, streaming uploads, site reports, one-click unsubscribe, and quiet 404 filtering for Vite scanner probes). Default \`npm run build\` keeps Node \`server.js\` + \`adapter-node\`.
- Public status/config reads (\`getMaintenance\`, \`getPlatformStatus\`, \`offerGoogle\`) use an in-isolate TTL + SWR cache (\`src/lib/server/publicCache.ts\`) with 1.5s caps, \`apiFetch\` caps SSR GETs at 4s, and Home streams projects & models so remote API latency never stalls initial UI paint. See \`docs/cloudflare-deployment.md\`.

### 3. \`relay/\` (Nomi Relay BaaS)

- **6 Rust crates** (\`relay-core\`, \`relay-control\`, \`relay-gateway\`, \`relay-migrate\`, \`relay-auth\`, \`relay-server\`) + **PostgREST** + **Deno 2.3.3 \`functions-runtime\`** + npm packages \`nomi-relay\` and \`nomi-relay-cli\`.
- Paid apps receive dedicated \`dev\` and \`production\` Postgres databases on Shipyard; free apps isolate inside \`app_<project>\` schemas with strict SQL migration linting (\`relay-migrate\`).

### 4. \`desk/\` (\`portal.nomi.build\`)

- SvelteKit 2 + Svelte 5 + Postgres workspace reusing \`../frontend-new/src/lib/ds\`. Hosts GTM ops, Launch Plan, Branches, Releases, Ask Nomi, Source Brain (\`/brain\`), and this Wiki (\`/wiki\`).
- Deploys to Shipyard via Docker (\`desk/Dockerfile\`, \`npm run build\`) triggered from \`desk-v*\` tags in \`.github/workflows/desk-release.yml\`, connecting directly to the VPS Postgres database.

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

Run \`frontend-new\` or \`desk\` in a second terminal when working on those surfaces (or run \`./scripts/bootstrap-designer.sh\` first on a fresh laptop):

\`\`\`bash
cd frontend-new && npm ci && npm run dev   # http://localhost:5175 (/ds & /redesign)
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
| \`frontend-new/\` | \`npm run check && npm run test:unit && npm run test:components && npm run build && npm run build:cf && npm run build:gallery && npm run test:e2e\` |
| \`desk/\` | \`npm run check && DESK_TEST_DATABASE_URL=... npm test && npm run build:cf\` |
| \`relay/\` | \`cargo test --workspace\` + \`deno task test\` + JS workspace tests |
| Repo-wide | \`scripts/check-no-ai-attribution.sh\` + \`no-comments\` check (\`.claude/agents/comment-sicko.md\`) |

## Design system & user-story lint

Any change to \`frontend-new/\` UI or \`docs/ux/\`:

\`\`\`bash
cd frontend-new
npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/
npx svelte-check --tsconfig ./tsconfig.json
\`\`\`

A new page needs a user story: \`node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>\`.`,
	},
	{
		slug: 'working-with-ai-agents',
		space: 'engineering',
		audience: 'technical',
		title: 'Zero-Setup AI Agents & Bundled Skill Playbook',
		summary: 'Zero-setup repo boot with the bundled skills, how to invoke each skill, Source Brain APIs, and zero-attribution git rules.',
		brainTab: 'agents',
		position: 3,
		body: `# Zero-Setup AI Agents & Bundled Skill Playbook

Opening \`nomi-v2\` in **Antigravity, Claude Code, Cursor, or Codex** requires zero manual plugin setup. Root rules (\`AGENTS.md\` + \`CLAUDE.md\`), session hooks (\`.claude/hooks/session-start.sh\` + \`design-guard.sh\`), and all **53 bundled skills** (\`.claude/skills/\`, with 33 core skills symlinked into \`.agents/skills/\`) load automatically. Read \`/nomi-interface-craft\` before building a screen, form, transition or flow.

## How to use the bundled skills

- **Explore & prototype:** \`/explain-interface\` (study a URL or screenshot), \`/reverse-engineer-website\` (URL-to-code REA-Web pipeline), \`/variant\` (compare 3 UI directions), \`/build-design\` (convert a Figma frame or mockup into Nomi \`$lib/ui/\` tokens & components), \`/design-to-code\` (screenshots, Figma, or URLs to responsive frontend code).
- **Build & polish (auto-loaded or \`/skill-name\`):** \`/design-system\` (Nomi v4 rules, user stories and Rule 0; loads by itself for UI work), \`/nomi-interface-craft\` (judgment and v4 motion, form, flow, and showcase values), \`/nomi-design-taste\` (product-owner visual taste, surface cleanliness, mobile gesture feel, and OG craft), \`/nomi-ui-flows\` (repo-synced screenshot-captured \`.flow.json\` flows, arrows, and Dev Mode element inspector in \`/flows\`), \`/design-taste-frontend\` (Taste Skill 2.6 art direction & responsive check), \`/product-design-rules\` (polished SaaS, dashboard & AI workspace discipline), \`/taste-copywriting\` (ordinary, precise UI & landing copy), \`/better-design-system\`, \`/better-layout\`, \`/better-ui\`, \`/better-colors\`, \`/better-typography\`, \`/better-motion\`, \`/better-writing\`, \`/bahasa-indonesia-plain\` (plain Indonesian UI copy).
- **Motion, mobile craft & interaction polish:** \`/animate\`, \`/animation-performance\`, \`/animation-vocabulary\`, \`/apple-design\`, \`/ask-emil\`, \`/choreograph\`, \`/emil-design-eng\`, \`/gestures\`, \`/mobile-native\`, \`/micro-interactions\`, \`/web-animations\`, \`/interactive-showcases\`, \`/find-animation-opportunities\`, \`/fix-layout-shift\`, \`/improve-animations\`, \`/interrupt-ui\`, \`/learn-taste\`, \`/remove-animations\`, \`/review-animations\`.
- **Stress-test states & mobile:** \`/state-machine\` (inspect Empty/Loading/Error/Populated side-by-side), \`/break\` (adversarial edge cases), \`/viewport-audit\` (\`320px\` to \`1440px\` sweep), \`/better-accessibility\` (WCAG 2.2 AA), \`/final-visual-gate\` (zero-tolerance final QA gate across Desktop, Tablet, Mobile, and 320px reflow), \`/attention-to-detail\` (pixel-level seam hygiene and 2x zoomed seam inspection in Dark & Light modes).
- **Pre-PR review & automation:** \`/interface-review\` (diff-only check before pushing), \`/ui-review\` (render-first width & Event Timing critique), \`/better-interface\` (full ranked audit), \`/token-mapping\` (read-only audit mapping raw CSS values to design tokens), \`/setup-design-system\` (resync project skill), \`/sora-train\` (isolated Sora local testing, blinded grading, and Keep-or-Revert evolution lab), \`/afk\`, \`/upskill\`.

Before changing a page, read its user story in \`docs/ux/INDEX.md\`; a new page needs one (\`node scripts/new-user-story.mjs\`). \`uxFlowLint.test.ts\` fails the PR otherwise.

Full copy-paste prompt recipes live in \`docs/design-engineering-guide.md\`.

## Machine-readable endpoints on \`portal.nomi.build\`

Both **Source Brain** and **Wiki** expose read-only endpoints guarded by Desk session auth or an \`Authorization: Bearer <DESK_BRAIN_TOKEN>\` header:

- \`GET /api/brain/llms.txt\` — Compact agent index and mandatory repo rules
- \`GET /api/brain/llms-full.txt\` — Full verified product, crew, architecture, design workflow, live Team & Plan, and live Wiki chapters
- \`GET /api/brain/context.json\` — Structured JSON context for subagent pipelines
- \`GET /api/wiki/export.md\` — Complete live Team Wiki exported as Markdown

\`\`\`bash
curl -H "Authorization: Bearer $DESK_BRAIN_TOKEN" https://portal.nomi.build/api/brain/llms-full.txt
\`\`\`

## Five rules for high-signal agent runs

1. **Read verified sources first** — Read \`AGENTS.md\`, \`frontend-new/src/lib/ui/INDEX.md\`, and \`origin/main\` (not stale local branches) before editing.
2. **Never accept placeholders** — Ban dummy filler text or invented metrics; confirm open product decisions directly.
3. **Translate rough prompts into a spec** — Name *Goal*, *Scope*, *Verified Constraints*, and *Definition of Done* before fanning out parallel subagents.
4. **One single PR into active staging & green CI** — Target \`origin/$(.github/scripts/pr-base.sh)\`, open/update the PR immediately when pushing, and fix every failing check until green.
5. **Zero AI attribution, ever** — Never include \`Co-Authored-By\`, \`Generated with\`, \`Assisted-by\`, robot emojis, or session links in commits, PRs, tags, or release notes (\`.githooks/commit-msg\` + \`no-ai-attribution.yml\`).`,
	},
];
