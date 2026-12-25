import type { Item, Member, WikiPage } from './types';

export type BrainSectionId =
	| 'overview'
	| 'crew'
	| 'architecture'
	| 'design'
	| 'playbook'
	| 'roadmap'
	| 'onboarding'
	| 'agents';

export type BrainSectionMeta = {
	id: BrainSectionId;
	label: string;
	summary: string;
};

export type DomainEntry = {
	host: string;
	surface: string;
	visibility: 'public' | 'internal';
	notes: string;
};

export type CrewMemberDoc = {
	id: string;
	name: string;
	agentType: string;
	crate: string;
	group: 'core' | 'builder' | 'specialist';
	colorVar: string;
	bgVar: string;
	inkVar: string;
	role: string;
	capabilities: string[];
	approvalPolicy: string;
};

export type WorkspaceDoc = {
	path: string;
	name: string;
	stack: string;
	port: string;
	deployTarget: string;
	summary: string;
	highlights: string[];
};

export type CommandStep = {
	title: string;
	command: string;
	detail: string;
};

export type DesignTokenSwatch = {
	token: string;
	cssVar: string;
	role: string;
	light: string;
	dark: string;
};

export type MilestoneDoc = {
	version: string;
	date: string;
	title: string;
	detail: string;
};

export type BacklogDoc = {
	area: string;
	source: string;
	status: 'open' | 'blocked' | 'in-progress';
	title: string;
	detail: string;
};

export type OnboardingRole = 'all' | 'engineer' | 'product' | 'gtm';

export type OnboardingStep = {
	id: string;
	phase: 'Day 0' | 'Day 1' | 'Day 2–3' | 'Week 1';
	roles: Exclude<OnboardingRole, 'all'>[];
	title: string;
	detail: string;
	command?: string;
	href?: string;
};

export type AgentBrief = {
	id: string;
	role: string;
	whenToUse: string;
	prompt: string;
};

export type LiveBrainSnapshot = {
	origin: string;
	members: Pick<Member, 'id' | 'name' | 'isFounder' | 'active' | 'email' | 'hasAccount'>[];
	items: Pick<Item, 'id' | 'title' | 'area' | 'owner' | 'status' | 'due' | 'notes'>[];
	wikiPages?: Pick<WikiPage, 'slug' | 'space' | 'audience' | 'title' | 'summary' | 'brainTab' | 'updatedAt' | 'body'>[];
};

export const RELATED_WIKI_BY_TAB: Record<BrainSectionId, string[]> = {
	overview: ['welcome-to-nomi', 'brand-voice-and-stealth-rules', 'legal-privacy-and-compliance'],
	crew: ['meet-the-crew'],
	architecture: ['system-architecture'],
	design: ['ux-gated-pipeline', 'design-language'],
	playbook: ['local-dev-and-ci', 'releases-for-non-engineers'],
	roadmap: ['content-and-daily-cadence', 'releases-for-non-engineers'],
	onboarding: ['welcome-to-nomi', 'local-dev-and-ci'],
	agents: ['working-with-ai-agents', 'brand-voice-and-stealth-rules'],
};

export const BRAIN_BASELINE = {
	version: 'v0.1.40',
	stagingBranch: 'staging/0.1.41',
	commitSha: '32eddcf0',
	updatedAt: '2026-12-11',
	portalHost: 'https://portal.nomi.build',
} as const;

export const BRAIN_SECTIONS: BrainSectionMeta[] = [
	{ id: 'overview', label: 'Overview', summary: 'Product promise, legal operator, domains, and stealth naming rule.' },
	{ id: 'crew', label: 'The Crew', summary: '12 built-in specialist agents, crates, approvals, and custom crew.' },
	{ id: 'architecture', label: 'Architecture', summary: '5 workspaces, 48 backend crates, Relay BaaS, Desk, and Native KMP.' },
	{ id: 'design', label: 'UX & Design', summary: 'Code-first DS v4: screenshot-captured /flows, user stories, design loop, lint and guards, bundled skills, tokens, and craft rules.' },
	{ id: 'playbook', label: 'Playbook', summary: 'Local dev boot, staging PR base, Desk releases, and code rules.' },
	{ id: 'roadmap', label: 'Team & Roadmap', summary: 'Live portal roster, live GTM plan, shipped milestones, and open backlog.' },
	{ id: 'onboarding', label: 'Onboarding', summary: 'Interactive Day 0 to Week 1 checklist by role.' },
	{ id: 'agents', label: 'Agent Fast-Boot', summary: 'Zero-setup 50-skill bundle, copy-ready prompts, and llms.txt / JSON endpoints.' },
];

export const PRODUCT_OVERVIEW = {
	name: 'Nomi',
	tagline: 'A small crew of agents that remembers, builds, works for you.',
	promise: 'A serious tool, and your work belongs to you.',
	positioning: 'Ownership, portability, no surprises. Closer to Linear, Vercel, and Railway than to Lovable or Base44.',
	audience: 'Indonesian builders, freelancers, UMKM owners, and non-coders; many already use Cursor or Claude Code.',
	languages: 'Bilingual English and Bahasa Indonesia via Paraglide JS (en.json + id.json).',
	operator: {
		entity: 'PT Gak Kemahalan Gak Kemurahan',
		nib: '2906260084705',
		address: 'Jl. Satria II No. 148, Grogol, Jakarta Barat 11460',
		legalEmail: 'legal@nomi.build',
		minimumAge: 18,
	},
	stealthRule: {
		source: 'docs/legal/FACTS.md',
		forbiddenNames: ['Shipyard', 'boat.dev', 'Relay', 'trian.space'],
		rule: 'Internal portal and engineering docs name real infrastructure explicitly. Public, marketing, and legal documents must never mention those four names—describe them only by role (app-hosting infrastructure, code-execution environment).',
	},
} as const;

export const NOMI_DOMAINS: DomainEntry[] = [
	{ host: 'nomi.build', surface: 'Landing & Legal', visibility: 'public', notes: 'Serves /welcome and /legal/*; redirects app routes to app.nomi.build.' },
	{ host: 'app.nomi.build', surface: 'Web Application', visibility: 'public', notes: 'Main Nomi workspace for users (chats, crew, projects, billing, settings).' },
	{ host: 'portal.nomi.build', surface: 'Nomi Desk & Source Brain', visibility: 'internal', notes: 'Internal @nomi.build portal for GTM, Branches, Releases, Team, and Source Brain (/brain).' },
	{ host: 'api.nomi.build', surface: 'Production API', visibility: 'public', notes: 'Rust/Axum backend (nomi-server) serving web, native, and WebSocket realtime.' },
	{ host: 'api-staging.nomi.build', surface: 'Staging API', visibility: 'internal', notes: 'Staging backend targeted by staging web and native builds.' },
	{ host: 'staging.nomi.build', surface: 'Staging Web', visibility: 'internal', notes: 'Staging web environment with noindex SEO guard.' },
	{ host: '*.apps.nomi.build', surface: 'Published User Apps', visibility: 'public', notes: 'Default wildcard domain for live apps built and deployed by Koda.' },
];

export const CREW_ROSTER: CrewMemberDoc[] = [
	{
		id: 'nomi',
		name: 'Nomi',
		agentType: 'chitchat',
		crate: 'nomi-agent-chitchat',
		group: 'core',
		colorVar: '--crew-nomi',
		bgVar: '--crew-nomi-bg',
		inkVar: '--crew-nomi-ink',
		role: 'Default conversational partner, memory steward, and crew delegator.',
		capabilities: ['Default chat entry', 'Long-term pgvector memory', 'Personality & voice', 'Delegates to specialists', 'Creates personal crew members'],
		approvalPolicy: 'No domain mutation tools; delegates specialized actions.',
	},
	{
		id: 'supervisor',
		name: 'Supervisor',
		agentType: 'supervisor',
		crate: 'nomi-agent-supervisor',
		group: 'core',
		colorVar: '--crew-supervisor',
		bgVar: '--crew-supervisor-bg',
		inkVar: '--crew-supervisor-ink',
		role: 'Cross-agent status coordinator, handoff announcer, and cancellation control.',
		capabilities: ['list_recent_agent_activity', 'stop_agents (this_chat / everything / agent)', 'Handoff phrasing'],
		approvalPolicy: 'Internal control plane; never a direct delegation target.',
	},
	{
		id: 'rena',
		name: 'Rena',
		agentType: 'planning',
		crate: 'nomi-agent-planning',
		group: 'builder',
		colorVar: '--crew-rena',
		bgVar: '--crew-rena-bg',
		inkVar: '--crew-rena-ink',
		role: 'Product and technical planner for apps, sites, and structured workflows.',
		capabilities: ['create_project (sveltekit, react, vue, astro, static)', 'save_design_brief', 'publish_project', 'Drafts executable plans (Run plan)', 'Delegates to Sora and Koda'],
		approvalPolicy: 'Keeps plans in draft until user approves execution.',
	},
	{
		id: 'sora',
		name: 'Sora',
		agentType: 'design',
		crate: 'nomi-agent-design',
		group: 'builder',
		colorVar: '--crew-sora',
		bgVar: '--crew-sora-bg',
		inkVar: '--crew-sora-ink',
		role: 'Visual designer owning app UI previews, presentation decks, and HTML videos.',
		capabilities: ['propose_directions', 'save_preview & read_preview', 'create_handoff (versioned to Koda)', 'review_build (N13 visual parity)', 'Decks & HTML videos exported via nomi-render (PDF, PPTX, MP4)', 'Connected MCP tools'],
		approvalPolicy: 'Requires approval for external connected MCP tool calls.',
	},
	{
		id: 'koda',
		name: 'Koda',
		agentType: 'coding',
		crate: 'nomi-agent-coding',
		group: 'builder',
		colorVar: '--crew-koda',
		bgVar: '--crew-koda-bg',
		inkVar: '--crew-koda-ink',
		role: 'Background full-stack software engineer writing code, migrations, and deploys.',
		capabilities: ['Runs in background (up to 60 tool turns)', 'File read/write/edit/search tools', 'run_command (Boat / Nirvana sandbox or WebContainer)', 'Relay migrations, Deno functions, and typed SDK wiring', 'publish_project'],
		approvalPolicy: 'publish_project requires explicit user approval.',
	},
	{
		id: 'iris',
		name: 'Iris',
		agentType: 'inspector',
		crate: 'nomi-agent-inspector',
		group: 'builder',
		colorVar: '--crew-iris',
		bgVar: '--crew-iris-bg',
		inkVar: '--crew-iris-ink',
		role: 'Read-only live app and database inspector with blind-by-default privacy.',
		capabilities: ['app_status', 'read_logs', 'list_tables', 'query_database (read-only SQL)', 'request_access'],
		approvalPolicy: 'Blind by default; requires project admin approval before reading raw log or row contents.',
	},
	{
		id: 'maya',
		name: 'Maya',
		agentType: 'files',
		crate: 'nomi-agent-files',
		group: 'specialist',
		colorVar: '--crew-maya',
		bgVar: '--crew-maya-bg',
		inkVar: '--crew-maya-ink',
		role: 'Attachment intake specialist for PDFs, spreadsheets, images, audio, and video.',
		capabilities: ['Reads and summarizes uploaded files', 'Routes <attachment id> payloads to specialists', 'Supports structured todo lists'],
		approvalPolicy: 'Read-only intake; delegates follow-up actions.',
	},
	{
		id: 'dana',
		name: 'Dana',
		agentType: 'money',
		crate: 'nomi-agent-money',
		group: 'specialist',
		colorVar: '--crew-dana',
		bgVar: '--crew-dana-bg',
		inkVar: '--crew-dana-ink',
		role: 'Personal finance tracker for expenses, income, and monthly budgets.',
		capabilities: ['log_transaction', 'list_transactions', 'set_budget & list_budgets', 'summarize_budget', 'set_month_start'],
		approvalPolicy: 'Advisory and recording only; never moves or transfers real money.',
	},
	{
		id: 'kala',
		name: 'Kala',
		agentType: 'reminders',
		crate: 'nomi-agent-reminders',
		group: 'specialist',
		colorVar: '--crew-kala',
		bgVar: '--crew-kala-bg',
		inkVar: '--crew-kala-ink',
		role: 'Timezone-aware reminders manager respecting quiet hours.',
		capabilities: ['add_reminder', 'show_reminders', 'edit_reminder', 'complete_reminder', 'remove_reminder'],
		approvalPolicy: 'Direct reminder CRUD without approval friction; worker fires without LLM cost.',
	},
	{
		id: 'tara',
		name: 'Tara',
		agentType: 'workspace',
		crate: 'nomi-agent-workspace',
		group: 'specialist',
		colorVar: '--crew-tara',
		bgVar: '--crew-tara-bg',
		inkVar: '--crew-tara-ink',
		role: 'Google Workspace specialist across Gmail, Calendar, Drive, Docs, and Sheets.',
		capabilities: ['14 Google Workspace tools', 'Gmail search/read/draft/send', 'Sheets read/append/update/create', 'Docs & Drive search', 'Calendar events & creation'],
		approvalPolicy: 'Requires explicit user approval for gmail_send and calendar_add_event.',
	},
	{
		id: 'raga',
		name: 'Raga',
		agentType: 'health',
		crate: 'nomi-agent-health',
		group: 'specialist',
		colorVar: '--crew-raga',
		bgVar: '--crew-raga-bg',
		inkVar: '--crew-raga-ink',
		role: 'Workout and fitness specialist connected to user Hevy accounts.',
		capabilities: ['17 Hevy tools', 'Workouts, routines, folders, exercise history', 'Body measurements'],
		approvalPolicy: 'Operates on user-provided Hevy API key with encrypted storage.',
	},
	{
		id: 'personality',
		name: 'Personality',
		agentType: 'personality',
		crate: 'nomi-agent-personality',
		group: 'specialist',
		colorVar: '--crew-personality',
		bgVar: '--crew-personality-bg',
		inkVar: '--crew-personality-ink',
		role: 'Manages how Nomi speaks globally or per chat with full version history.',
		capabilities: ['set_personality', 'reset_chat_personality', 'list_personality_versions', 'rollback_personality'],
		approvalPolicy: 'Versioned updates with instant rollback.',
	},
];

export const CUSTOM_CREW_NOTES = [
	'Admins can create global dynamic agents and users can create up to 20 personal crew members via POST /api/agents.',
	'Each custom member has a versioned soul.md, private agent_records CRUD storage, and per-tool permissions (allow / ask / never) from ToolCatalog.',
	'User-extensible SKILL.md packs (nomi-skills + nomi-tools-skills) attach domain playbooks to any crew member on demand via read_skill.',
];

export const WORKSPACES: WorkspaceDoc[] = [
	{
		path: 'backend/',
		name: 'Core Platform Backend',
		stack: 'Rust 1.99.1 · Axum 0.7 · SQLx 0.7 · Postgres 16 + pgvector · EMQX 5.8.9',
		port: '8080',
		deployTarget: 'Shipyard (backend image)',
		summary: '48-crate Cargo workspace running the HTTP/WS API, multi-agent turn engine, background workers, sandboxes, rendering, billing, and legal compliance.',
		highlights: [
			'nomi-app hosts both nomi-orchestrator and standalone worker binaries; nomi-worker owns 14 background loops via spawn_all.',
			'nomi-tool + 12 modular nomi-tools-* crates power built-in and dynamic crew capabilities via ToolCatalog.',
			'nomi-render exports Sora decks (PDF, pure-Rust OOXML PPTX) and HTML videos (MP4) using on-demand headless Chromium + ffmpeg.',
			'nomi-sandbox abstracts remote execution across BoatProvider (boat.dev) and NirvanaProvider (api.nirvanalabs.io/v1) with admin runtime switching.',
			'nomi-payment handles Xendit and DOKU hosted checkouts; nomi-storage uses Biznet NEO S3 in West Java.',
		],
	},
	{
		path: 'frontend-new/',
		name: 'Web App v2 & Design System v4',
		stack: 'SvelteKit 2.70 · Svelte 5 runes · Tailwind v4 · Paraglide EN/ID · Vite 8 · Cloudflare Workers',
		port: '5175 (prod 3000 / CF Workers)',
		deployTarget: 'Cloudflare Workers + Static Assets (nomi-web, nomi-gallery via staging.yml / release.yml; nomi-gallery is production only, also alone via gallery-release.yml)',
		summary: 'Code-first Nomi Design System v4 ($lib/ui/ + /ds portal + /redesign full-app preview) alongside legacy $lib/ds surfaces and real-backend E2E.',
		highlights: [
			'Nomi DS v4 lives in src/lib/ui/ (OKLCH tokens, 15 primitives, 35 blocks, 6 shells, two-way INDEX.md) with live Desktop/Tablet/Mobile showcase at /ds.',
			'Dual-adapter build: DEPLOY_TARGET=cloudflare (npm run build:cf) uses @sveltejs/adapter-cloudflare + Smart Placement and wraps the Worker with cloudflare/proxy.js (WebSocketPair relay, streaming uploads, site reports, one-click unsubscribe, quiet 404 on Vite scanner probes); default npm run build keeps server.js + adapter-node.',
			'Non-blocking SSR across remote API: public status/config calls use src/lib/server/publicCache.ts (edge TTL + SWR + 1.5s timeout), apiFetch caps SSR GETs at 4s, and Home streams projects & models without blocking initial paint.',
			'Gated by svelte-check, uiSystemLint.test.ts + ds lint, unit + cloudflare/proxy.test.js + Chromium component tests, Playwright E2E, and real-backend E2E.',
			'Full Desktop, Tablet, and Mobile product flows preview live at /redesign across Dark & Light modes.',
			'Every user-facing page has a user story in docs/ux/flows/ paired with a screenshot-captured .flow.json manifest (Dark & Light WebP captures under docs/ux/flows/captures/, zero .pen files); uxFlowLint.test.ts enforces coverage, valid captures, and honest status: proposed → designed → building → shipped.',
		],
	},
	{
		path: 'relay/',
		name: 'Nomi Relay (BaaS)',
		stack: 'Rust 1.99.1 (6 crates) · PostgREST · Deno 2.3.3 · npm SDK & CLI',
		port: '8080 / 8000 (functions)',
		deployTarget: 'Shipyard (per-project <app>-backend) + npm registry',
		summary: 'Nomi’s own Backend-as-a-Service providing every generated app with Postgres, REST + RLS, Auth, S3 Storage, Realtime WebSockets, and Deno Functions.',
		highlights: [
			'6 Rust crates: relay-core, relay-control, relay-gateway, relay-migrate (SQL safety linter), relay-auth, relay-server.',
			'relay/functions-runtime runs TypeScript handlers in sandboxed per-project Deno workers with cron scheduling.',
			'Publishes zero-dependency nomi-relay JS SDK and nomi-relay-cli to npm via trusted publishing.',
			'Free projects isolate via app_<project> schema; paid projects get dedicated dev and production Postgres databases.',
		],
	},
	{
		path: 'desk/',
		name: 'Nomi Desk (portal.nomi.build)',
		stack: 'SvelteKit 2.70 · Svelte 5 runes · Tailwind v4 · Postgres · $ds shared · Node 22',
		port: '5180 (prod 3000)',
		deployTarget: 'Shipyard Docker (desk/Dockerfile via desk-release.yml)',
		summary: 'Unified internal team portal for GTM content calendar, Launch Plan, GitHub Branches & Releases, Ask Nomi (⌘K), Team management, and Source Brain.',
		highlights: [
			'Restricted to @nomi.build accounts with scrypt password hashing and SHA-256 session cookies.',
			'Borrows Nomi’s exact design system directly from ../frontend-new/src/lib/ds via link-ds.mjs.',
			'Deploys to Shipyard via Docker (`desk/Dockerfile`) with direct private Postgres access and automatic SQL migrations on startup.',
			'Controls platform and native release tags with 2-approval production gating and live GitHub Actions pipeline polling.',
			'Hosts Source Brain (/brain) and read-only agent context APIs (/api/brain/llms.txt, llms-full.txt, context.json).',
		],
	},
	{
		path: 'native/',
		name: 'Native Apps & Rust SDK',
		stack: 'Kotlin Multiplatform · Compose Multiplatform · Rust nomi-sdk (UniFFI)',
		port: 'API via NOMI_API_URL',
		deployTarget: 'GitHub Releases via native-release.yml (APK/AAB, IPA, DMG, DEB, MSI)',
		summary: 'Android, iOS, macOS, Linux, and Windows apps backed by a shared Rust engine (SQLite WAL local store, offline outbox, multiplexed WebSocket).',
		highlights: [
			'Redesigned onto Nomi.pen design tokens and phone/chat parity in Nov–Dec 2026.',
			'Never commits backend URLs to git; reads nomi.apiUrl / NOMI_API_URL at build time.',
			'Released from Desk Releases (Native app toggle) with debug or release build type support.',
		],
	},
];

export const TURN_LIFECYCLE = [
	{ step: '01', label: 'Ingest', detail: 'POST /api/sessions/:id/messages inserts the message and enqueues a turn_jobs row (HTTP 202).' },
	{ step: '02', label: 'Dispatch', detail: 'nomi-worker wakes via Postgres LISTEN/NOTIFY (5s fallback), acquires a per-session lock, and runs intent routing across built-in + enabled dynamic crew.' },
	{ step: '03', label: 'Execute', detail: 'nomi-agent-core loads pgvector memory, personality, skills, and tools; pauses cleanly on approval gates or spawns background delegations (e.g. Koda).' },
	{ step: '04', label: 'Stream', detail: 'Live token chunks, tool targets, and presence events publish through EMQX MQTT and fan out over /api/realtime/ws to web and native clients.' },
];

export const SOURCE_OF_TRUTH_ORDER = [
	{ rank: '1', source: 'frontend-new/src/lib/ui/', role: 'Single source of truth for Nomi DS v4: OKLCH tokens.css, 15 primitives, 35 product blocks, and 6 responsive shells. Code wins over static mockups.' },
	{ rank: '2', source: 'frontend-new/src/lib/ui/INDEX.md', role: 'Two-way CI-enforced component index listing every primitive, block, shell, and when not to use each one.' },
	{ rank: '3', source: 'http://localhost:5175/flows, /ds & /redesign', role: 'Live Screenshot-Captured Flow Book (.flow.json + Dark/Light WebP screenshots via npm run flows:snap), interactive Design System Portal, and full redesigned app preview.' },
	{ rank: '4', source: 'docs/ux/INDEX.md + docs/ux/flows/', role: 'One user story (.md + .flow.json + WebP captures, zero .pen files) per page: routes, happy path, five states, viewports, and the $lib/ui blocks used. Add one with node scripts/new-user-story.mjs.' },
	{ rank: '5', source: 'AGENTS.md + docs/design-engineering-guide.md', role: 'Code-first craft rules, zero-to-PR designer playbook, and the 53 pre-bundled design skills in .claude/skills/ (33 core skills symlinked in .agents/skills/).' },
];

export const UX_GATES = [
	{ gate: '01 · Reuse', owner: 'Designer / Agent', artifact: 'docs/ux/INDEX.md, src/lib/ui/INDEX.md & /ds', action: 'Read the page\'s user story, check existing primitives, blocks, and shells, and port a $lib/ds twin before creating anything new. Single-use components stay beside their route; promote on Rule of Two.' },
	{ gate: '02 · Build', owner: 'Design Engineer', artifact: 'routes/* or $lib/ui/*', action: 'Compose one-way layers (tokens → primitives → blocks → shells) with closed union props, bare Mascots, OKLCH tokens, and all 5 states.' },
	{ gate: '03 · Lint', owner: 'Mechanical CI', artifact: 'uiSystemLint.test.ts + uxFlowLint.test.ts + design-guard.sh', action: 'Forbids .pen files in docs/ux/flows/, validates .flow.json + WebP captures, enforces user-story coverage and honest status, two-way INDEX.md sync, presentational boundaries, closed unions, zero raw hex, zero transition:all, WCAG 2.2 inputs, and zero comments.' },
	{ gate: '04 · Snap & Visual QA', owner: 'Design Engineer', artifact: 'npm run flows:snap + 6-viewport browser check', action: 'Run npm run flows:snap to capture live Dark & Light WebP screenshots into /flows, then verify Desktop (1280×800), Tablet (820×1180), and Mobile (390×844 + 320px reflow) in Dark & Light modes with 0 console errors and 0 overflow.' },
	{ gate: '05 · Ship', owner: 'Staging PR', artifact: 'origin/$(.github/scripts/pr-base.sh)', action: 'Open one PR targeting active staging with screenshots, Closes KAN-XX, zero AI attribution, and watch CI until 100% green.' },
];

export const DESIGN_TOKENS: DesignTokenSwatch[] = [
	{ token: 'bg / --nv-bg', cssVar: '--nm-bg', role: 'Obsidian / Alabaster canvas (never pure #000 in Dark mode)', light: '#F6F6F4', dark: '#0A0A0B' },
	{ token: 'surface / --nv-surface', cssVar: '--nm-surface', role: 'macOS inset stage, cards, inputs, headers (Light --nv-surface is pure white oklch(1 0 0) for crisp Aura frames)', light: '#FFFFFF', dark: '#111113' },
	{ token: 'surface-2 / --nv-surface-2', cssVar: '--nm-surface-2', role: 'Hover fills, active pills, subtle tracks', light: '#EDEDEA', dark: '#18181B' },
	{ token: 'border / --nv-border', cssVar: '--nm-border', role: '1px structural dividers and inset image outlines', light: '#E4E4E0', dark: '#1F1F23' },
	{ token: 'accent / --nv-accent', cssVar: '--nm-accent', role: 'Nomi Emerald primary CTAs & live states', light: '#1E9A58', dark: '#7BE3A4' },
	{ token: 'warning / --nv-warn', cssVar: '--nm-warning', role: 'Waiting, unread badge, needs attention', light: '#A3660A', dark: '#E8B04A' },
	{ token: 'danger / --nv-danger', cssVar: '--nm-danger', role: 'Errors and destructive confirmations', light: '#C93C32', dark: '#F07B72' },
];

export const DESIGN_RULES = {
	character: 'Fast, minimal, modern agentic workspace for builders. Obsidian/Alabaster OKLCH neutrals carry hierarchy, pure white Light --nv-surface anchors Aura frames, Nomi emerald drives primary actions, and zero-scrim slide drawers keep mobile fluid.',
	typography: 'Geist for UI and prose; Geist Mono for paths, IDs, costs, timestamps, and kbd. Tabular numbers on counters. Mobile inputs >= 16px.',
	mandatoryStates: ['Empty', 'Loading (borderless text-shimmer + tool target)', 'Error (plain cause + Retry)', 'Populated (real Indonesian data)', 'Mobile (390px + 320px reflow, 44px touch targets)'],
	honestyRules: [
		'Never hide cost; estimate before expensive actions and never guess cost on failure.',
		'No orb spinners or fake progress bars creeping to 90%; use borderless ThinkingTimeline with real tool and target.',
		'Export / eject repo is never harder to find than upgrade.',
		'Real Indonesian fixtures only: Warung Kopi Bu Siti, Rp 249.000, 26 Jul 2026, Budi Santoso.',
	],
	componentRules: [
		'Rule 0: before creating a $lib/ui component, port its $lib/ds twin (chat alone has about 80 parts) with v4 tokens and props.',
		'Route-local by default; promote to primitives/ (no Nomi knowledge) or blocks/ (Nomi composite) only when a second story needs it, and name those stories.',
		'Promoting means an INDEX.md line with "use X instead when…" and a /ds specimen with every state.',
		'Shells (app-wide frames) are rare: only when two product areas share a new top-level layout.',
	],
	bannedPatterns: [
		'Raw hex colors in component styles or Tailwind arbitrary values (use --nv-* OKLCH tokens)',
		'Wrapping Nomi Mascots inside avatar circles or cards (always render bare)',
		'Gradient overlays on community thumbnails (use real 16:9 images with 1px translucent inset outline)',
		'Generic black primary CTAs instead of Nomi emerald, buzzwords (magic, effortless, sparkles), or transition: all',
	],
};

export type DesignSkillDoc = { name: string; group: 'craft' | 'workflow' | 'nomi'; use: string };

export const DESIGN_SKILLS: DesignSkillDoc[] = [
	{ name: 'design-system', group: 'nomi', use: 'Nomi DS v4 structure, user stories, Rule 0 and the "not X, use Y" rules. Loads for any UI work in frontend-new or desk.' },
	{ name: 'nomi-ui-flows', group: 'nomi', use: 'Screenshot-captured .flow.json schema, npm run flows:snap Dark & Light WebP capture workflow, connected flow arrows, and /flows verification (zero .pen in docs/ux/flows/).' },
	{ name: 'nomi-interface-craft', group: 'nomi', use: 'Judgment and v4 values learned from the Interfaces magazine: when to animate, motion tokens, multi-step flows, sheets, gates, forms and the hand-off checklist.' },
	{ name: 'nomi-design-taste', group: 'nomi', use: 'Product-owner design taste distilled from visual reviews: pure-white aura surfaces, zero shadow/scrim slide drawers, Crew terminology, optical centering, and minimalist OG/card craft.' },
	{ name: 'final-visual-gate', group: 'nomi', use: 'Zero-tolerance final visual, alignment, overflow, and interactive QA gate across Desktop, Tablet, Mobile, and 320px reflow in Light and Dark modes.' },
	{ name: 'attention-to-detail', group: 'nomi', use: 'Pixel-level seam hygiene, 0px hairline T-junctions, flush split-pane borders, zero redundant copy, and 2x zoomed seam inspection in Dark and Light modes.' },
	{ name: 'build-design', group: 'nomi', use: 'Turn a Figma frame or a design image into UI built from $lib/ui tokens and components.' },
	{ name: 'better-interface', group: 'craft', use: 'One ranked review of a screen or flow across accessibility, layout, writing, type, colour, UI and motion.' },
	{ name: 'better-accessibility', group: 'craft', use: 'Keyboard and focus, ARIA, accessible names, forms, announcements, motion and zoom against WCAG 2.2.' },
	{ name: 'better-layout', group: 'craft', use: 'Grouping, alignment, reading order and responsive structure that survives resizing and Bahasa Indonesia copy.' },
	{ name: 'better-ui', group: 'craft', use: 'Exact radius, shadow, optical alignment and icon states for polished surfaces.' },
	{ name: 'better-typography', group: 'craft', use: 'Type scale, spacing, numerals, wrapping, truncation and punctuation.' },
	{ name: 'better-colors', group: 'craft', use: 'Palettes, semantic token names, format conversion and contrast checks.' },
	{ name: 'better-motion', group: 'craft', use: 'What should animate and with which duration, easing and distance.' },
	{ name: 'better-writing', group: 'craft', use: 'Labels, errors, empty states and confirmations in Nomi\'s voice.' },
	{ name: 'bahasa-indonesia-plain', group: 'craft', use: 'Plain Indonesian UI copy: kamu, active voice, one idea per sentence, errors that say what to do next.' },
	{ name: 'better-design-system', group: 'craft', use: 'Structure, naming, props, tokens, index and lint of the component library.' },
	{ name: 'animate', group: 'craft', use: 'Build an animation from scratch with exact decisions on purpose, properties, curve, duration, interruption, and exit.' },
	{ name: 'animation-performance', group: 'craft', use: 'Keep web animations inside the frame budget using composite-only properties and off-main-thread transitions.' },
	{ name: 'animation-vocabulary', group: 'craft', use: 'Reverse-lookup glossary turning a motion description into its exact design-engineering term.' },
	{ name: 'apple-design', group: 'craft', use: 'Fluid, physical motion, springs, sheets, optical typography, and restraint translated for the web.' },
	{ name: 'ask-emil', group: 'craft', use: 'Focused design-engineering consultation for tricky UI polish and interaction decisions.' },
	{ name: 'choreograph', group: 'craft', use: 'Coordinate multi-element entrances, staggers, view swaps, and shared-element morphs as one cohesive motion.' },
	{ name: 'emil-design-eng', group: 'craft', use: 'Design-engineering craft for press and hover states, popover origins, tooltip timing, and subtle tactile details.' },
	{ name: 'gestures', group: 'craft', use: 'Build 1:1 interruptible drag, swipe, fling, and bottom-sheet interactions.' },
	{ name: 'mobile-native', group: 'craft', use: 'Make a web app feel native on phones: hover media guards, tap highlights, dvh, input zoom, and safe areas.' },
	{ name: 'design-taste-frontend', group: 'craft', use: 'Taste Skill 2.6: brief-specific art direction, distinctive landing, product, portfolio, and dashboard builds, plain language, and local responsive browser check.' },
	{ name: 'product-design-rules', group: 'craft', use: 'Product design discipline for polished SaaS, consumer apps, dashboards, and AI workspaces: restrained neutrals, surface elevation hierarchy, grounded prompt bars, and anti-cliche UI craft.' },
	{ name: 'taste-copywriting', group: 'craft', use: 'Write or edit website and interface copy in ordinary, precise language with 3-second hero clarity and action-named controls.' },
	{ name: 'micro-interactions', group: 'craft', use: 'Add or match hover, press, focus-visible, toggle, copy, and input feedback with lightweight CSS transitions.' },
	{ name: 'web-animations', group: 'craft', use: 'Add or match page-level load entrances, scroll reveals, staggers, marquees, and counters from measured motion specs.' },
	{ name: 'interactive-showcases', group: 'craft', use: 'Build real, accessible DOM showcases (tabs, accordions, sliders, pricing toggles, code tabs, product demos) with keyboard support.' },
	{ name: 'setup-design-system', group: 'workflow', use: 'Rewrite the design-system skill when it no longer matches the code.' },
	{ name: 'sora-train', group: 'workflow', use: 'Run the isolated Sora Local Testing & Evolution Lab: Gen-0 baselines, actor swarms, blinded visual grading, Keep-or-Revert mutation loops, and curated global craft lessons.' },
	{ name: 'interface-review', group: 'workflow', use: 'Review a branch or PR for the interface problems it introduced or regressed.' },
	{ name: 'viewport-audit', group: 'workflow', use: 'Check every width from 320px to desktop, fix what breaks and save before/after screenshots.' },
	{ name: 'state-machine', group: 'workflow', use: 'Render every state of a component on a throwaway page with mock data and a switcher.' },
	{ name: 'break', group: 'workflow', use: 'Stress-test a component under every scenario that can reach it.' },
	{ name: 'variant', group: 'workflow', use: 'Build several variants of a component side by side and pick one.' },
	{ name: 'explain-interface', group: 'workflow', use: 'Explain how a site, effect or animation was built from a URL or screenshot.' },
	{ name: 'find-animation-opportunities', group: 'workflow', use: 'Audit a UI for places that lack purposeful motion and reject unnecessary animation.' },
	{ name: 'fix-layout-shift', group: 'workflow', use: 'Locate and eliminate CLS and post-interaction layout jumps at their root cause.' },
	{ name: 'improve-animations', group: 'workflow', use: 'Produce a prioritized motion audit and implementation roadmap across a codebase.' },
	{ name: 'interrupt-ui', group: 'workflow', use: 'Test every animation mid-flight to eliminate jumps, restarts, and blocked input.' },
	{ name: 'learn-taste', group: 'workflow', use: 'Distill repeatable visual and interaction taste heuristics from reviewed references.' },
	{ name: 'remove-animations', group: 'workflow', use: 'Find and subtract unnecessary motion from high-frequency and functional surfaces.' },
	{ name: 'review-animations', group: 'workflow', use: 'Critique motion diffs for timing, easing, interruption, and reduced-motion compliance.' },
	{ name: 'design-to-code', group: 'workflow', use: 'Transform screenshots, Figma frames, mockups, or live URLs into responsive, accessible frontend code with visual-diff checks.' },
	{ name: 'reverse-engineer-website', group: 'workflow', use: 'Rebuild a live public website from its URL: capture, probe motion and widgets, build with design-to-code, visually diff, and review.' },
	{ name: 'ui-review', group: 'workflow', use: 'Render-first critique of a screen, flow, or build across widths and accessibility probes, ranked into blocking, should-fix, and note.' },
	{ name: 'token-mapping', group: 'workflow', use: 'Read-only audit mapping hardcoded style values (hex, px, shadows) onto a project\'s existing design tokens.' },
	{ name: 'upskill', group: 'workflow', use: 'Study past sessions and propose the skills, hooks and automations that would save the most time.' },
	{ name: 'afk', group: 'workflow', use: 'Work through the project while you are away and leave a report with a local branch.' },
];

export type DesignLintDoc = { name: string; file: string; when: string; checks: string[] };

export const DESIGN_LINT: DesignLintDoc[] = [
	{
		name: 'uiSystemLint.test.ts',
		file: 'frontend-new/src/lib/ui/lint/uiSystemLint.test.ts',
		when: 'CI on every frontend-new PR; locally with the lint command below.',
		checks: ['INDEX.md lists every primitive, block and shell, both ways', 'One-way layers: primitives → blocks → shells', 'Presentational only: no $app/*, $lib/server/* or fetch()', 'Closed union props, no boolean look flags', 'No raw hex in styles, no transition: all', 'No number inputs or paste blocking for codes', 'No code comments'],
	},
	{
		name: 'uxFlowLint.test.ts',
		file: 'frontend-new/src/lib/ui/lint/uxFlowLint.test.ts',
		when: 'CI on every frontend-new or docs/ux PR.',
		checks: ['Forbids any .pen file under docs/ux/flows/', 'Validates every .flow.json manifest and verifies every referenced Dark/Light WebP capture exists on disk', 'docs/ux/INDEX.md and docs/ux/flows/ stay in sync', 'Every user-facing page is covered by a story', 'Routes and src/lib/ui paths in stories exist', 'Each status carries its detail: designed needs states and blocks, building needs every state designed and a PR, shipped needs an e2e', 'A shipped story\'s route no longer imports $lib/ds'],
	},
	{
		name: 'design-guard.sh',
		file: '.claude/hooks/design-guard.sh',
		when: 'After every agent edit, without blocking.',
		checks: ['Names the user stories of the page being edited, or prints the command to add one', 'INDEX.md entry for new $lib/ui files', 'Presentational boundary, raw hex, transition: all and OTP input warnings'],
	},
	{
		name: '$lib/ds lint and twins',
		file: 'frontend-new/src/lib/ds/lint',
		when: 'CI on every frontend-new PR.',
		checks: ['Legacy design system rules while screens migrate', 'test:twins: components the old frontend/ app copies keep their props'],
	},
];

export const DESIGN_LINT_COMMAND = 'cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/ && npx svelte-check --tsconfig ./tsconfig.json';

export const USER_STORIES = {
	index: 'docs/ux/INDEX.md',
	total: 54,
	byStatus: [
		{ status: 'proposed', count: 11, meaning: 'Story and acceptance agreed; no design yet.' },
		{ status: 'designed', count: 10, meaning: 'Works in /redesign with happy path, states, viewports and $lib/ui blocks written down; missing states are named.' },
		{ status: 'building', count: 8, meaning: 'Production route moving to $lib/ui; every state designed and the PR linked.' },
		{ status: 'shipped', count: 25, meaning: 'Production route renders with $lib/ui, has a Playwright e2e, every box ticked.' },
		{ status: 'deprecated', count: 0, meaning: 'Replaced by another story.' },
	],
	byDomain: [
		{ domain: 'AUTH', count: 8, area: 'Sign-up, sign-in and legal' },
		{ domain: 'HOME', count: 5, area: 'Home and crew' },
		{ domain: 'CHAT', count: 11, area: 'Chat with the crew' },
		{ domain: 'BUILD', count: 9, area: 'Build workspace and studios' },
		{ domain: 'APPS', count: 4, area: 'Apps hub' },
		{ domain: 'INBOX', count: 3, area: 'Inbox and approvals' },
		{ domain: 'SET', count: 9, area: 'Settings' },
		{ domain: 'SYS', count: 1, area: 'System states' },
		{ domain: 'MARKET', count: 4, area: 'Waitlist, manifesto and the closed beta' },
	],
	addCommand: 'node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>',
	migrationOrder: 'home → chat → build → apps → inbox → auth → settings, then remove $lib/ds and /redesign',
};

export const LOCAL_DEV_COMMANDS: CommandStep[] = [
	{
		title: 'Zero-setup designer & agent bootstrap (fresh clone)',
		command: './scripts/bootstrap-designer.sh',
		detail: 'Wires .githooks/commit-msg (zero AI attribution), verifies every bundled skill, installs frontend-new deps, and prints /ds & /redesign URLs.',
	},
	{
		title: 'Create a feature branch off latest staging',
		command: 'git fetch origin && git switch -c feat/<slug> "origin/$(.github/scripts/pr-base.sh)"',
		detail: 'Every PR targets the newest staging/<version> branch, never main directly.',
	},
	{
		title: 'Start Postgres, EMQX, backend, and legacy frontend',
		command: 'set -a && source backend/.env && set +a && ./scripts/dev.sh',
		detail: 'Boots Docker Postgres 16+pgvector (:5432), EMQX (:1883), nomi-orchestrator (:8080), and legacy frontend (:5173).',
	},
	{
		title: 'Run frontend-new v2 (with /flows, /ds & /redesign)',
		command: 'cd frontend-new && npm ci && npm run dev',
		detail: 'Runs SvelteKit v2 on http://localhost:5175 serving /flows (Screenshot-Captured Flow Book), /ds (Design System v4), and /redesign.',
	},
	{
		title: 'Capture fresh Dark & Light screenshots for /flows',
		command: 'cd frontend-new && npm run build && npm run flows:snap',
		detail: 'Launches Playwright against the built app, captures real Desktop (1280×800) & Mobile (390×844) WebP screenshots plus .inspect.json DOM/token maps for /flows Dev Mode into docs/ux/flows/captures/, and updates .flow.json manifests.',
	},
	{
		title: 'Run Nomi Desk (portal.nomi.build locally)',
		command: 'cd desk && npm ci && npm run dev',
		detail: 'Runs the internal portal on http://localhost:5180 using desk/.env.',
	},
	{
		title: 'Open a pull request against current staging',
		command: 'gh pr create --base "$(.github/scripts/pr-base.sh)"',
		detail: 'Targets the active staging/<version> branch directly (prefer a single PR; never target another feature branch).',
	},
];

export const ENGINEERING_RULES = [
	{
		title: 'Branching & single PR to staging',
		detail: 'main stays golden and releasable. Every PR targets the newest staging/<version> branch printed by .github/scripts/pr-base.sh — never main and never another feature branch. Prefer one single PR over stacked feature chains, open/update the PR immediately when pushing, and never push directly to staging/** or release/**.',
	},
	{
		title: 'Release governance via Desk',
		detail: 'Deploys only run from tags cut in Desk Releases: vX.Y.Z-stagingN (staging), vX.Y.Z (production), desk-vX.Y.Z (portal/desk, production only), native-vX.Y.Z[-stagingN] (native apps), gallery-vX.Y.Z (design-system gallery, production only), refs-vX.Y.Z (Sora references, production only). Production requires 2 approvals on the exact commit (founder/CTO + co-founder); founder or CTO can publish directly.',
	},
	{
		title: 'No AI attribution, ever',
		detail: 'Never add Co-Authored-By, Generated with, Assisted-by, robot emojis, or session links in commits, PRs, tags, or release notes. Enforced by .githooks/commit-msg and no-ai-attribution.yml.',
	},
	{
		title: 'No comments rule',
		detail: 'Code explains itself via clear names, types, and structure. Run the no-comments audit (comment-sicko.md) before handoff; only license headers, external platform constraints, public API contracts, or RFC links survive.',
	},
	{
		title: 'CI quality gates (fix red PRs until green)',
		detail: 'Every failing/red CI check on a PR must be investigated and fixed until green. Backend enforces Rust 1.99.1 + cargo llvm-cov coverage floors; frontend-new enforces check, unit + Chromium component tests, build, Cloudflare Workers + gallery dry-run builds, and Playwright + real-backend E2E; desk enforces check, Postgres DB tests, and Cloudflare Workers dry-run build.',
	},
];

export const SHIPPED_MILESTONES: MilestoneDoc[] = [
	{ version: 'v0.1.36', date: 'Dec 2026', title: 'Sora decks & HTML videos + Presentation Studio export', detail: 'Sora generates decks and videos directly; nomi-render exports PDF, pure-Rust PPTX, and MP4 via on-demand headless Chromium + ffmpeg.' },
	{ version: 'v0.1.35', date: 'Dec 2026', title: 'Desk Branches, Releases & Native APK/AAB publishing', detail: 'Platform and Native release management in portal.nomi.build with 2-approval prod gate, founder/CTO bypass, and debug/release native toggles.' },
	{ version: 'v0.1.34', date: 'Dec 2026', title: 'Multi-provider sandboxes (Boat + Nirvana)', detail: 'Admin sandbox provider switcher and per-provider toggles supporting boat.dev and Nirvana Labs alongside WebContainer fallback.' },
	{ version: 'v0.1.33', date: 'Nov–Dec 2026', title: 'Native KMP Pen redesign & MQTT realtime', detail: 'Replaced Material 3 in native Android/iOS/Desktop apps with Nomi.pen tokens, mobile OAuth handoff, and MQTT project streams.' },
	{ version: 'v0.1.30', date: 'Nov 2026', title: 'Backend refactor trilogy: Tool crates, nomi-worker, Crew Skills', detail: 'Split tools into 12 nomi-tools-* crates, extracted 14 background loops into nomi-worker, and launched user-extensible SKILL.md packs.' },
];

export const OPEN_BACKLOG: BacklogDoc[] = [
	{ area: 'UX · Chat Files', source: 'docs/ux/proposals/UXP-001-chat-files-end-to-end.md', status: 'blocked', title: 'Chat files end-to-end (17 gaps, 7 P0s)', detail: 'Needs product sign-off on retention, HEIC conversion, and OCR cost before story CHAT-04 can be designed.' },
	{ area: 'UX · User Stories', source: 'docs/ux/INDEX.md', status: 'open', title: 'Move 18 designed stories to building', detail: 'The /redesign previews lack most empty, loading and error states; each designed story lists what is missing. Then migrate production routes from $lib/ds to $lib/ui, home → chat → build → apps → inbox → auth → settings.' },
	{ area: 'Backend · Projects', source: 'frontend-new/BACKEND_TODO.md', status: 'open', title: 'GitHub repo import, deploy cancel, and chat last-agent metadata', detail: 'Remaining v2 backend gaps: private GitHub repo import with Koda review, cancel deploy, collaboration queue timing, and last_message.agent_type for mobile Chats.' },
	{ area: 'Infra · Sandbox', source: 'docs/sandbox-runtime.md', status: 'open', title: 'Live boat.dev rollout & 24-hour soak test', detail: 'Implementation and fake-provider load tests pass; live 10-sandbox soak and production staging migration rehearsal remain owed.' },
	{ area: 'Infra · Shipyard', source: 'docs/shipyard-todo.md', status: 'open', title: 'Structured log lines API + Relay-on-Shipyard scale-to-zero', detail: 'Traffic and resource metrics landed; structured log streaming (item 3) and Relay scale-to-zero spec await completion.' },
];

export const ONBOARDING_STEPS: OnboardingStep[] = [
	{
		id: 'day0-access',
		phase: 'Day 0',
		roles: ['engineer', 'product', 'gtm'],
		title: 'Activate your @nomi.build account on portal.nomi.build',
		detail: 'Sign in with your invite or default team password, set your own password, and check Team and Plan.',
		href: '/team',
	},
	{
		id: 'day0-promise',
		phase: 'Day 0',
		roles: ['engineer', 'product', 'gtm'],
		title: 'Read the product promise and stealth naming rule',
		detail: 'Internalize "a serious tool, and your work belongs to you" plus docs/legal/FACTS.md so internal infra names never leak into public copy.',
	},
	{
		id: 'day0-hooks',
		phase: 'Day 0',
		roles: ['engineer', 'product'],
		title: 'Clone the monorepo and run the 1-command bootstrap',
		detail: 'Wires .githooks (enforcing zero AI attribution), installs frontend-new dependencies, and verifies every pre-bundled design & engineering skill.',
		command: './scripts/bootstrap-designer.sh',
	},
	{
		id: 'day1-local-stack',
		phase: 'Day 1',
		roles: ['engineer'],
		title: 'Boot the local stack with fake LLM/embeddings',
		detail: 'Copy backend/.env.example, set AUTH_EMAIL_CODES=off and LLM_PROVIDER=fake, then launch Postgres, EMQX, backend, and frontend-new.',
		command: 'set -a && source backend/.env && set +a && ./scripts/dev.sh',
	},
	{
		id: 'day1-pen-and-ds',
		phase: 'Day 1',
		roles: ['product', 'engineer'],
		title: 'Walk through /flows, /ds, /redesign, and the Design Engineering Playbook',
		detail: 'Inspect live-captured user flows at http://localhost:5175/flows, browse all 15 primitives, 35 blocks, and 6 shells at /ds, preview full Desktop/Tablet/Mobile flows at /redesign, and read docs/design-engineering-guide.md and docs/ux/INDEX.md.',
	},
	{
		id: 'day1-gtm-cadence',
		phase: 'Day 1',
		roles: ['gtm', 'product'],
		title: 'Review the @nomibuild rotation and weekly targets',
		detail: 'Check Calendar, Channels, and My week in Desk (Tue/Thu/Sat/Sun @nomibuild slots + founder weekly 3 reels, 3 X posts, 10 DMs/day).',
		href: '/calendar',
	},
	{
		id: 'day2-crew-audit',
		phase: 'Day 2–3',
		roles: ['engineer', 'product'],
		title: 'Trace one full crew turn end to end',
		detail: 'Follow a chat request from frontend-new → nomi-server → turn_jobs → nomi-worker → Rena/Sora/Koda → EMQX → /api/realtime/ws.',
	},
	{
		id: 'day2-desk-agent',
		phase: 'Day 2–3',
		roles: ['gtm', 'product'],
		title: 'Run Ask Nomi (⌘K) in Desk and inspect the Launch Plan',
		detail: 'Practice drafting posts or updating plan items with the built-in Desk agent and check open launch blockers on Plan.',
		href: '/plan',
	},
	{
		id: 'week1-first-pr',
		phase: 'Week 1',
		roles: ['engineer'],
		title: 'Ship your first PR against the current staging branch',
		detail: 'Branch off origin/$(.github/scripts/pr-base.sh), pass all CI checks, run the no-comments pass, and watch your release in Desk Releases.',
		command: 'gh pr create --base "$(.github/scripts/pr-base.sh)"',
		href: '/releases',
	},
	{
		id: 'week1-release-flow',
		phase: 'Week 1',
		roles: ['product', 'gtm', 'engineer'],
		title: 'Observe a staging and production release in Desk',
		detail: 'Understand how Branches cuts staging/release branches and how 2-approval production tags roll out to Shipyard.',
		href: '/branches',
	},
];

export const AGENT_HARNESS_STEPS = [
	{
		step: '1',
		title: 'Anchor the branch first',
		detail: 'Always verify you are reading origin/main or the active staging branch from .github/scripts/pr-base.sh before quoting architecture or editing files.',
	},
	{
		step: '2',
		title: 'Load the machine-readable context pack',
		detail: 'Fetch /api/brain/llms-full.txt (or /api/brain/context.json) using a Desk session or Authorization: Bearer <DESK_BRAIN_TOKEN> so the agent gets verified facts + live team/plan state in one read.',
	},
	{
		step: '3',
		title: 'Use the pre-bundled skills & code-first gates',
		detail: 'Opening the repo auto-loads AGENTS.md and all 53 bundled skills in .claude/skills/ (33 core skills symlinked into .agents/skills/). Read the page\'s story in docs/ux/INDEX.md, build UI from src/lib/ui/INDEX.md, pass uiSystemLint.test.ts + uxFlowLint.test.ts + svelte-check, keep zero code comments, and enforce zero AI attribution.',
	},
	{
		step: '4',
		title: 'Translate raw asks into a spec before spawning subagents',
		detail: 'Write a concise PRD or contract markdown file naming Goal, Scope, Verified Constraints, and Definition of Done, then fan out parallel builder and verifier subagents against that exact file.',
	},
];

export const AGENT_BRIEFS: AgentBrief[] = [
	{
		id: 'master',
		role: 'Master Project Context (Any Agent)',
		whenToUse: 'Paste at the start of a new Antigravity, Claude Code, Cursor, or Codex session to boot from zero to full Nomi accuracy.',
		prompt: `You are joining the Nomi engineering & product team (nomi.build).
Read CLAUDE.md and AGENTS.md on origin/main (baseline v0.1.38 / staging/0.1.39), or fetch https://portal.nomi.build/api/brain/llms-full.txt.

Core facts:
- Product promise: "A serious tool, and your work belongs to you." Positioned like Linear / Vercel / Railway for Indonesian builders, freelancers, UMKM owners, and non-coders.
- Monorepo workspaces: backend/ (48 Rust 1.99.1 crates: nomi-server, nomi-worker, 12 crew agents, 12 nomi-tools-* crates, nomi-render, nomi-sandbox [Boat + Nirvana]), frontend-new/ (SvelteKit 2 / Svelte 5 / Tailwind v4 rebuilt 1:1 from Nomi.pen), relay/ (multi-tenant & per-project BaaS + Deno functions + npm SDK/CLI), desk/ (internal team portal at portal.nomi.build), native/ (KMP Android/iOS/Desktop + Rust nomi-sdk).
- Crew: Nomi, Supervisor, Rena, Sora (UI previews + decks + HTML videos), Koda, Iris, Maya, Dana, Kala, Tara, Raga, Personality, plus custom Personal/Dynamic crew (soul.md + SKILL.md).
- Non-negotiable rules:
  1. Never hallucinate or leave placeholders; confirm unknowns explicitly.
  2. Branch from origin/$(.github/scripts/pr-base.sh) and open one single PR targeting that staging/<version> branch directly (never target another feature branch, and never push to main/staging/release directly). When asked to push, open/update the PR and fix any failing CI checks until green.
  3. Zero AI attribution in commits, PRs, tags, or release notes.
  4. No narration comments (follow comment-sicko.md).
  5. Public/legal copy must obey docs/legal/FACTS.md stealth naming rule (never name Shipyard, boat.dev, Relay, or trian.space externally).`,
	},
	{
		id: 'fullstack',
		role: 'Full-Stack / Backend Engineer Subagent',
		whenToUse: 'Use when spawning a subagent for backend/, relay/, or desk/ features and bug fixes.',
		prompt: `Role: Nomi Full-Stack Engineer.
Repo rules:
- Base your branch on origin/$(.github/scripts/pr-base.sh) and open one single PR targeting that staging/<version> branch (never stack onto another feature branch). Fix any failing PR CI checks until green.
- Rust toolchain is pinned to 1.99.1 in backend/ and relay/ (sqlx 0.7.4 constraint).
- Backend API lives in nomi-server; background loops live in nomi-worker; tools live in nomi-tool + nomi-tools-*.
- Frontend (frontend-new/, gallery) and Desk (desk/) deploy to Cloudflare Workers via DEPLOY_TARGET=cloudflare (npm run build:cf) while keeping default adapter-node builds intact: keep server code Workers-compatible (no runtime node:fs asset reads, keep desk DB queries inside runWithRequestDb, mirror frontend-new/server.js proxy routes in frontend-new/cloudflare/proxy.js, see docs/cloudflare-deployment.md).
- Keep code self-documenting with zero narration comments. Write tests first and run the full verification chain before reporting done.
- Zero AI attribution anywhere in commits or PR descriptions. Report exact commands run and verified results only.`,
	},
	{
		id: 'design-engineer',
		role: 'Design Engineer · Zero-Setup (Page Flows & DS v4)',
		whenToUse: `Use for any UI, user story, or Design System PR in frontend-new/. The ${DESIGN_SKILLS.length} design skills load on clone.`,
		prompt: `Role: Nomi Design Engineer (code-first).
Read first: AGENTS.md, docs/ux/INDEX.md (user stories), frontend-new/src/lib/ui/INDEX.md, and docs/design-engineering-guide.md.
Skills: the ${DESIGN_SKILLS.length} design skills (attention-to-detail, nomi-design-taste, final-visual-gate, design-system, nomi-interface-craft, nomi-ui-flows, bahasa-indonesia-plain, sora-train, product-design-rules, 19 Interfaces.dev, 16 Emil Kowalski, 2 Taste Skill 2.6, and 7 REA-Web) are bundled in .claude/skills/ (33 core skills symlinked in .agents/skills/). Read .claude/skills/nomi-interface-craft/SKILL.md and .claude/skills/nomi-ui-flows/SKILL.md before building a screen, form, transition or flow.

Track the work on Portal:
- Call nomi_start_task before writing code and use the branch it returns. Put "Closes KAN-<n>" in the PR body and call nomi_link_pr right after opening the PR. No MCP client: scripts/nomi-task.sh.

Build:
- Code is the source of truth, and /redesign is the approved v4 look: start from its views and wire them to the real API instead of drawing a new screen.
- Read the page's user story first and update its .md, .flow.json, and real WebP screenshots (npm run flows:snap) in the same PR — never create .pen files under docs/ux/flows/. A new page needs a story: node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route <route>. Status follows production, and uxFlowLint enforces it.
- Reuse $lib/ui primitives, blocks, and shells. Port a $lib/ds twin before writing a new component. Single-use components stay beside their route; promote to $lib/ui only on Rule of Two.
- One-way layers (tokens.css → primitives → blocks → shells → routes), presentational-only $lib/ui, closed union props, OKLCH --nv-* tokens, Nomi emerald primary actions, bare Mascots.
- A new or changed $lib/ui component gets its /ds entry in frontend-new/src/routes/ds/catalog.ts with a live specimen, and its line in frontend-new/src/lib/ui/INDEX.md, in the same PR.
- $lib/ds twins keep their props because the old app still uses them: run npm run test:twins after touching one. Admin screens use the v3 $lib/ds/admin components.

Copy:
- Every string goes through Paraglide (m.*). Add new keys at the end of frontend-new/messages/en.json and frontend-new/messages/id.json, then run npm run i18n.
- Natural Indonesian (kamu/kita, the way people actually talk) and real content (Rp 249.000, Budi Santoso, 26 Jul 2026), never filler text. Public copy follows the stealth naming rule in docs/legal/FACTS.md.

Backend boundary:
- A frontend-new branch never edits backend/. Record a missing API in frontend-new/BACKEND_TODO.md and leave the step out of the UI. CI fails a PR that touches both unless the backend owner adds the backend-from-frontend label.

Done means:
- All 5 states (Empty, Loading, Error, Populated, Mobile), checked at Desktop 1280×800, Tablet 820×1180, and Mobile 390×844 with 320px reflow, in Dark and Light.
- Every animation has a reduced-motion form and was watched at 0.125× speed. The PR lists what you saw running and what you did not; anything unseen is called unverified.
- cd frontend-new && npx vitest run --project unit src/lib/ui/lint/ src/lib/ds/lint/ && npm run check, plus npm run test:twins when $lib/ds changed.
- Branch from origin/$(.github/scripts/pr-base.sh) and open one PR into that staging branch with Desktop and Mobile screenshots, CI green, zero code comments, and zero AI attribution.`,
	},
	{
		id: 'cpo-product',
		role: 'CPO / Product & PRD Partner Agent',
		whenToUse: 'Use when turning Mario’s raw ideas into crisp PRDs, UX briefs, or prioritized roadmap specs.',
		prompt: `Role: Nomi Product & Architecture Partner working with Mario (Co-founder & CPO).
Workflow:
1. Ground every recommendation in verified facts from origin/main and portal.nomi.build (/api/brain/llms-full.txt). Never invent metrics, features, or dates; list open questions explicitly.
2. Translate requests into structured, subagent-ready markdown specs (Goal, Audience, Verified Constraints, Acceptance Criteria, Zero-Placeholder Checklist).
3. Enforce Nomi's product bar: ownership/portability, visible cost, honest progress states, Indonesian user realism, and docs/legal/FACTS.md stealth naming on external surfaces.
4. Close with a short Prompt Revision Note showing how to make the next ask even sharper.`,
	},
];

export type BrainSearchHit = {
	section: BrainSectionId;
	sectionLabel: string;
	title: string;
	subtitle: string;
	detail: string;
};

export function searchBrain(query: string, snapshot?: Pick<LiveBrainSnapshot, 'members' | 'items' | 'wikiPages'>): BrainSearchHit[] {
	const needle = query.trim().toLowerCase();
	if (!needle) return [];

	const hits: BrainSearchHit[] = [];
	const pushIf = (section: BrainSectionId, sectionLabel: string, title: string, subtitle: string, detail: string) => {
		const hay = `${title} ${subtitle} ${detail}`.toLowerCase();
		if (hay.includes(needle)) hits.push({ section, sectionLabel, title, subtitle, detail });
	};

	pushIf('overview', 'Overview', PRODUCT_OVERVIEW.promise, PRODUCT_OVERVIEW.operator.entity, `${PRODUCT_OVERVIEW.positioning} ${PRODUCT_OVERVIEW.audience}`);
	pushIf(
		'overview',
		'Overview',
		'External stealth naming rule',
		PRODUCT_OVERVIEW.stealthRule.source,
		`${PRODUCT_OVERVIEW.stealthRule.rule} ${PRODUCT_OVERVIEW.stealthRule.forbiddenNames.join(' ')}`,
	);
	for (const d of NOMI_DOMAINS) pushIf('overview', 'Overview', d.host, d.surface, `${d.visibility} ${d.notes}`);
	for (const c of CREW_ROSTER) pushIf('crew', 'The Crew', `${c.name} (${c.agentType})`, c.crate, `${c.role} ${c.capabilities.join(' ')} ${c.approvalPolicy}`);
	for (const w of WORKSPACES) pushIf('architecture', 'Architecture', w.name, `${w.path} · ${w.stack}`, `${w.summary} ${w.highlights.join(' ')}`);
	for (const t of TURN_LIFECYCLE) pushIf('architecture', 'Architecture', `Turn ${t.step}: ${t.label}`, 'Orchestrator pipeline', t.detail);
	for (const s of SOURCE_OF_TRUTH_ORDER) pushIf('design', 'UX & Design', s.source, `Priority #${s.rank}`, s.role);
	for (const g of UX_GATES) pushIf('design', 'UX & Design', `${g.gate} · ${g.owner}`, g.artifact, g.action);
	for (const tk of DESIGN_TOKENS) pushIf('design', 'UX & Design', tk.token, `${tk.cssVar} (${tk.light} / ${tk.dark})`, tk.role);
	for (const sk of DESIGN_SKILLS) pushIf('design', 'UX & Design', `/${sk.name}`, `Bundled skill · ${sk.group}`, sk.use);
	for (const l of DESIGN_LINT) pushIf('design', 'UX & Design', l.name, l.file, `${l.when} ${l.checks.join(' ')}`);
	for (const st of USER_STORIES.byStatus) pushIf('design', 'UX & Design', `User stories · ${st.status}`, `${st.count} of ${USER_STORIES.total} · ${USER_STORIES.index}`, st.meaning);
	for (const r of DESIGN_RULES.componentRules) pushIf('design', 'UX & Design', 'Component rule', 'frontend-new/src/lib/ui', r);
	for (const cmd of LOCAL_DEV_COMMANDS) pushIf('playbook', 'Playbook', cmd.title, cmd.command, cmd.detail);
	for (const r of ENGINEERING_RULES) pushIf('playbook', 'Playbook', r.title, 'Engineering governance', r.detail);
	for (const m of SHIPPED_MILESTONES) pushIf('roadmap', 'Team & Roadmap', `${m.version} · ${m.title}`, m.date, m.detail);
	for (const b of OPEN_BACKLOG) pushIf('roadmap', 'Team & Roadmap', b.title, `${b.area} · ${b.source}`, b.detail);
	for (const step of ONBOARDING_STEPS) pushIf('onboarding', 'Onboarding', step.title, `${step.phase} · ${step.roles.join(', ')}`, `${step.detail} ${step.command ?? ''}`);
	for (const brief of AGENT_BRIEFS) pushIf('agents', 'Agent Fast-Boot', brief.role, brief.whenToUse, brief.prompt);

	if (snapshot) {
		for (const m of snapshot.members) {
			pushIf('roadmap', 'Team & Roadmap', m.name, m.isFounder ? 'Founder' : 'Content team', `${m.email ?? ''} ${m.active ? 'active' : 'inactive'}`);
		}
		for (const item of snapshot.items) {
			pushIf('roadmap', 'Team & Roadmap', item.title, `${item.area} · ${item.owner} · ${item.status}`, item.notes);
		}
	}

	if (snapshot?.wikiPages) {
		for (const wp of snapshot.wikiPages) {
			const brainTab = (wp.brainTab as BrainSectionId | null) ?? 'overview';
			pushIf(brainTab, `Wiki · ${wp.space}`, wp.title, `${wp.audience} · /wiki/${wp.slug}`, `${wp.summary} ${wp.body}`);
		}
	}

	return hits;
}

export function renderLlmsTxt(origin: string): string {
	const base = origin.replace(/\/$/, '');
	return [
		'# Nomi Source Brain',
		'',
		`> Internal knowledge base and AI-agent onboarding hub for Nomi (${BRAIN_BASELINE.version}, staging base ${BRAIN_BASELINE.stagingBranch}).`,
		`> Hosted inside Nomi Desk at ${base}/brain.`,
		'',
		'## Machine-Readable Endpoints',
		`- [Full Source Brain Markdown](${base}/api/brain/llms-full.txt): Complete verified product, crew, architecture, UX gate, release playbook, live portal team/plan, and live Team Wiki snapshot.`,
		`- [Team Wiki Markdown Export](${base}/api/wiki/export.md): Complete GitBook-style Team Wiki handbook for non-technical and technical readers.`,
		`- [Structured Agent Context JSON](${base}/api/brain/context.json): Programmatic JSON feed for subagents and orchestrators.`,
		`- [Interactive Knowledge Base](${base}/brain): Searchable Source Brain inside portal.nomi.build.`,
		`- [Team Wiki](${base}/wiki): Editable GitBook-style handbook inside portal.nomi.build.`,
		'',
		'## Non-Negotiable Agent Rules',
		`- Branch from origin/$(.github/scripts/pr-base.sh) (currently ${BRAIN_BASELINE.stagingBranch}) and prefer one single PR directly into staging/<version> (never another feature branch); fix any failing PR CI checks until green; never push directly to main, staging/**, or release/**.`,
		'- Zero AI attribution in commits, PRs, tags, or release notes.',
		'- Follow the code-first Design Engineering workflow (src/lib/ui/INDEX.md -> /ds -> npm run flows:snap -> /flows -> uiSystemLint.test.ts + uxFlowLint.test.ts -> 6-viewport QA, zero .pen files in docs/ux/flows/) with zero code comments.',
		`- External Stealth Naming Rule (${PRODUCT_OVERVIEW.stealthRule.source}): never name ${PRODUCT_OVERVIEW.stealthRule.forbiddenNames.join(', ')} in public or legal docs.`,
		'',
		'## Sections Covered',
		...BRAIN_SECTIONS.map((s) => `- ${s.label}: ${s.summary}`),
		'',
	].join('\n');
}

export function renderLlmsFull(snapshot: LiveBrainSnapshot): string {
	const base = snapshot.origin.replace(/\/$/, '');
	const activeMembers = snapshot.members.filter((m) => m.active);
	const openItems = snapshot.items.filter((i) => i.status !== 'done');
	const doneItems = snapshot.items.filter((i) => i.status === 'done');

	const lines: string[] = [
		'# Nomi Source Brain — Full Verified Context',
		'',
		`Baseline: ${BRAIN_BASELINE.version} (${BRAIN_BASELINE.commitSha}) · PR base: ${BRAIN_BASELINE.stagingBranch} · Portal: ${base}/brain`,
		'',
		'## 1. Product Overview & Legal Facts',
		`- Name: ${PRODUCT_OVERVIEW.name} — ${PRODUCT_OVERVIEW.tagline}`,
		`- Core promise: ${PRODUCT_OVERVIEW.promise}`,
		`- Positioning: ${PRODUCT_OVERVIEW.positioning}`,
		`- Audience: ${PRODUCT_OVERVIEW.audience}`,
		`- Languages: ${PRODUCT_OVERVIEW.languages}`,
		`- Operator: ${PRODUCT_OVERVIEW.operator.entity} (NIB ${PRODUCT_OVERVIEW.operator.nib}), ${PRODUCT_OVERVIEW.operator.address}. Legal/PDP contact: ${PRODUCT_OVERVIEW.operator.legalEmail}. Minimum age: ${PRODUCT_OVERVIEW.operator.minimumAge}.`,
		`- External Stealth Naming Rule (${PRODUCT_OVERVIEW.stealthRule.source}): ${PRODUCT_OVERVIEW.stealthRule.rule}`,
		'',
		'### Domains',
		...NOMI_DOMAINS.map((d) => `- ${d.host} (${d.surface}, ${d.visibility}): ${d.notes}`),
		'',
		'## 2. The Crew (12 Built-in Agents + Custom Crew)',
		...CREW_ROSTER.map(
			(c) => `- **${c.name}** (\`${c.agentType}\`, \`${c.crate}\`, ${c.group}): ${c.role} Capabilities: ${c.capabilities.join('; ')}. Approval: ${c.approvalPolicy}`,
		),
		...CUSTOM_CREW_NOTES.map((n) => `- Custom crew: ${n}`),
		'',
		'## 3. System Architecture (5 Workspaces)',
		...WORKSPACES.flatMap((w) => [
			`### ${w.name} (\`${w.path}\`)`,
			`- Stack: ${w.stack}`,
			`- Port: ${w.port} · Deploy: ${w.deployTarget}`,
			`- Summary: ${w.summary}`,
			...w.highlights.map((h) => `  - ${h}`),
		]),
		'',
		'### Turn Execution Lifecycle',
		...TURN_LIFECYCLE.map((t) => `- Step ${t.step} (${t.label}): ${t.detail}`),
		'',
		'## 4. Code-First Design Engineering & Design System v4',
		'### Source of Truth Hierarchy',
		...SOURCE_OF_TRUTH_ORDER.map((s) => `${s.rank}. ${s.source} — ${s.role}`),
		'',
		'### Code-First Design Engineering Loop',
		...UX_GATES.map((g) => `- ${g.gate} (${g.owner} → ${g.artifact}): ${g.action}`),
		'',
		'### Visual & Copy Rules',
		`- Character: ${DESIGN_RULES.character}`,
		`- Typography: ${DESIGN_RULES.typography}`,
		`- 5 Mandatory States: ${DESIGN_RULES.mandatoryStates.join(', ')}`,
		...DESIGN_RULES.honestyRules.map((r) => `- Honesty: ${r}`),
		...DESIGN_RULES.bannedPatterns.map((b) => `- Avoid: ${b}`),
		...DESIGN_RULES.componentRules.map((r) => `- Components: ${r}`),
		'',
		'### User stories',
		`- ${USER_STORIES.total} stories in ${USER_STORIES.index}: ${USER_STORIES.byStatus.map((s) => `${s.count} ${s.status}`).join(', ')}.`,
		...USER_STORIES.byStatus.map((s) => `- ${s.status}: ${s.meaning}`),
		`- By area: ${USER_STORIES.byDomain.map((d) => `${d.domain} ${d.count} (${d.area})`).join(', ')}.`,
		`- Add one: \`${USER_STORIES.addCommand}\``,
		`- Migration order: ${USER_STORIES.migrationOrder}.`,
		'',
		'### Lint & guards',
		`- Run: \`${DESIGN_LINT_COMMAND}\``,
		...DESIGN_LINT.map((l) => `- ${l.name} (${l.file}; ${l.when}): ${l.checks.join('; ')}.`),
		'',
		'### Bundled skills',
		...DESIGN_SKILLS.map((sk) => `- /${sk.name} (${sk.group}): ${sk.use}`),
		'',
		'## 5. Engineering & Release Playbook',
		...ENGINEERING_RULES.map((r) => `- **${r.title}**: ${r.detail}`),
		'',
		'### Verified Commands',
		...LOCAL_DEV_COMMANDS.map((c) => `- ${c.title}: \`${c.command}\` — ${c.detail}`),
		'',
		'## 6. Live Team Roster (from Portal Database)',
		...(activeMembers.length
			? activeMembers.map((m) => `- ${m.name} — ${m.isFounder ? 'Founder' : 'Content team'}${m.email ? ` (${m.email})` : ''}`)
			: ['- No active team members seeded yet.']),
		'',
		'## 7. Live GTM & Launch Plan (from Portal Database)',
		...(openItems.length
			? openItems.map((i) => `- [${i.status.toUpperCase()}] (${i.area}) ${i.title} — Owner: ${i.owner}${i.due ? ` · Due: ${i.due}` : ''}${i.notes ? ` · ${i.notes}` : ''}`)
			: ['- All launch plan items are currently marked done.']),
		...(doneItems.length ? [`- Completed plan items: ${doneItems.length}`] : []),
		'',
		'## 8. Shipped Engineering Milestones & Open Backlog',
		...SHIPPED_MILESTONES.map((m) => `- ${m.version} (${m.date}) ${m.title}: ${m.detail}`),
		...OPEN_BACKLOG.map((b) => `- [${b.status.toUpperCase()}] ${b.area} (${b.source}): ${b.title} — ${b.detail}`),
		'',
		'## 9. Agent Harness Setup',
		...AGENT_HARNESS_STEPS.map((s) => `${s.step}. ${s.title}: ${s.detail}`),
		'',
	];

	if (snapshot.wikiPages?.length) {
		lines.push(
			'## 10. Live Team Wiki Chapters (from Portal Database)',
			...snapshot.wikiPages.flatMap((w) => [
				`### ${w.title} (/wiki/${w.slug})`,
				`- Space: ${w.space} · Audience: ${w.audience} · Updated: ${w.updatedAt}`,
				`- Summary: ${w.summary}`,
				'',
				w.body.trim(),
				'',
			]),
		);
	}

	return lines.join('\n');
}

export function buildAgentContext(snapshot: LiveBrainSnapshot) {
	return {
		baseline: BRAIN_BASELINE,
		portal: snapshot.origin.replace(/\/$/, ''),
		overview: PRODUCT_OVERVIEW,
		domains: NOMI_DOMAINS,
		crew: CREW_ROSTER,
		customCrew: CUSTOM_CREW_NOTES,
		workspaces: WORKSPACES,
		turnLifecycle: TURN_LIFECYCLE,
		sourceOfTruth: SOURCE_OF_TRUTH_ORDER,
		uxGates: UX_GATES,
		designTokens: DESIGN_TOKENS,
		designRules: DESIGN_RULES,
		designSkills: DESIGN_SKILLS,
		designLint: DESIGN_LINT,
		designLintCommand: DESIGN_LINT_COMMAND,
		userStories: USER_STORIES,
		commands: LOCAL_DEV_COMMANDS,
		engineeringRules: ENGINEERING_RULES,
		shippedMilestones: SHIPPED_MILESTONES,
		openBacklog: OPEN_BACKLOG,
		onboarding: ONBOARDING_STEPS,
		agentHarness: AGENT_HARNESS_STEPS,
		agentBriefs: AGENT_BRIEFS,
		live: {
			members: snapshot.members.filter((m) => m.active).map((m) => ({
				id: m.id,
				name: m.name,
				role: m.isFounder ? 'founder' : 'team',
				email: m.email,
			})),
			planItems: snapshot.items.map((i) => ({
				id: i.id,
				title: i.title,
				area: i.area,
				owner: i.owner,
				status: i.status,
				due: i.due,
				notes: i.notes,
			})),
			wikiPages: (snapshot.wikiPages ?? []).map((w) => ({
				slug: w.slug,
				space: w.space,
				audience: w.audience,
				title: w.title,
				summary: w.summary,
				brainTab: w.brainTab,
				updatedAt: w.updatedAt,
				body: w.body,
			})),
		},
	};
}
