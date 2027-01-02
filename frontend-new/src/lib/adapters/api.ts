import type { BuildMode, BuildOrder, Taken } from './build';

// The backend's own shapes, as the app shell reads them (backend/crates/nomi-server/src/routes).
// Only the fields v2 uses; the adapters next to this file turn them into the design system's props.

/** `GET /api/profile`. */
export type Profile = {
	display_name: string | null;
	username: string | null;
	email: string;
	avatar_url: string | null;
};

/** `GET /api/preferences`. */
export type Preferences = {
	theme: 'light' | 'dark' | 'system';
	timezone: string;
	language: string;
	/** False until the person saved a timezone: `timezone` is then only the UTC fallback. */
	has_stored_timezone: boolean;
	/** A region like "en-GB" for numbers and dates; null follows the language. */
	formats?: string | null;
	/** The crew member (an `agent_type`) new chats start with; null is Nomi. */
	default_agent?: string | null;
	/** Enter sends (the default); off, Enter makes a new line and ⌘/Ctrl+Enter sends. */
	enter_sends?: boolean;
	show_reply_tokens?: boolean;
};

/** `GET|PUT /api/notifications/reminder-preferences`: local times in the person's zone. */
export type ReminderPreferences = { push_reminders: boolean; quiet_hours: QuietHours | null };
export type QuietHours = { start: string; end: string };

/** `GET /api/usage/brief`. */
export type UsageBrief = {
	plan: { id: string; name: string; monthly_tokens: number; custom_quota: boolean };
	month: string;
	tokens_used: number;
	/** A bigger plan is offered than theirs. */
	can_upgrade: boolean;
};

/** One crew member in `GET /api/agents` (`{ agents }`). */
export type CrewMember = {
	agent_type: string;
	name: string;
	role: string;
	is_dynamic: boolean;
	shape?: string | null;
	tone?: string | null;
	motion?: string | null;
	enabled?: boolean;
	is_own?: boolean;
	tools?: string[];
	/** What it's doing for this person right now, across all chats. */
	state: 'working' | 'waiting' | 'done' | 'idle';
	status: string;
};

/** An active agent session in a chat (`GET /api/sessions/:id/agent-status`). */
export type AgentStatus = {
	agent_session_id: string;
	agent_type: string;
	current_phase: string;
	current_phase_detail: string | null;
};

/** One chat in `GET /api/sessions` (`{ sessions }`), latest first. */
export type SessionSummary = {
	id: string;
	channel?: string;
	chat_type?: string;
	title: string | null;
	last_message: { content: string; created_at: string; agent_type?: string | null } | null;
	updated_at: string;
	/** The project this chat is the own chat of (Build). */
	project_id: string | null;
	pinned: boolean;
	/** Since when it's pinned (newest pin first is the list's job). */
	pinned_at?: string | null;
	in_project_id: string | null;
	/** A crew member is at work in it right now. */
	agent_active?: boolean;
	working_agent?: string | null;
	working_since?: string | null;
	agents?: string[];
	parent_session_id?: string | null;
	parent_title?: string | null;
	external_ref_id?: string | null;
	sub_session_count?: number;
};

export type OrgRole = 'owner' | 'admin' | 'member';

/** One workspace in `GET /api/orgs`. */
export type OrgSummary = { id: string; name: string; role: OrgRole; members: number; projects: number };

/** `GET /api/orgs`: the person's workspaces, and the one projects are listed from (null until picked). */
export type OrgList = { orgs: OrgSummary[]; project_org_id: string | null };

// The chat's shapes (backend/crates/nomi-server/src/routes/sessions.rs, message_rerun.rs and
// model_options.rs). The content blocks the chat core reads are typed; the rest pass through as
// `{ kind }` for the rich replies to draw.

/** What a failed run's Try again reruns (nomi_agent_core::content_block::RetryTarget). */
export type RetryTarget = { target: 'turn'; turn_job_id: string } | { target: 'delegation'; delegation_id: string } | { target: 'last_message' };

/**
 * A message's content block. `reasoning` is the crew's thinking; `run_failed` an error bubble
 * (with a retry when trying again can help); `quota_notice` the month's allowance used up;
 * `suggestions` follow-ups to ask; `stopped` what a stop ended.
 */
export type ContentBlock = { kind: string; [field: string]: unknown };

/** The blocks the chat core reads, by their fields. */
export type KnownBlock =
	| { kind: 'reasoning'; text: string }
	| { kind: 'run_failed'; retry?: RetryTarget }
	| { kind: 'quota_notice'; reason: string }
	| { kind: 'suggestions'; items: string[] }
	| { kind: 'stopped'; tasks: unknown[] };

export type MessageMemory = { id: string; content: string; kind: string };

/** One message in `GET /api/sessions/:id/messages` (`{ messages, has_more }`), oldest first. */
export type MessageItem = {
	id: string;
	sender: 'user' | 'assistant';
	content: string;
	content_blocks: ContentBlock[] | null;
	created_at: string;
	my_feedback: 'up' | 'down' | null;
	agent_display_name: string | null;
	memory_count: number;
	steps?: { tool: string; detail: string | null; ok: boolean; output?: string }[];
	sources?: { title: string | null; url: string }[];
	/** A teammate's message in a shared project chat. */
	author_name?: string;
	edited_at?: string | null;
	/** Earlier takes of the person's message and its replies. */
	versions?: number;
	saved_memories?: MessageMemory[];
	used_memories?: MessageMemory[];
	project_version?: number;
};

/** A message with its markdown rendered (and sanitised) on the server. */
export type RenderedMessage = MessageItem & { content_html: string };

/** `POST /api/sessions/:id/messages`: the person's message, and the supervisor's answer when it
 * was a stop (nothing is queued then). */
export type SendResult = { user_message: MessageItem; supervisor_reply?: MessageItem; taken?: Taken };

/** `POST …/regenerate` and `PATCH …/messages/:id`: the latest turn running again. */
export type RerunResult = { message_id: string; version: number; total: number; edited_at: string | null };

/** One earlier take of a person's message (`GET …/versions`), its replies rendered. */
export type MessageVersion = {
	version: number;
	text: string;
	replies: { content: string; content_html: string; agent_display_name: string | null; created_at: string }[];
	created_at: string;
};

/** `GET /api/sessions/:id/thinking` (`Default` in the picker is medium). */
export type ThinkingLevel = 'low' | 'medium' | 'high' | 'max';

/** One model a chat can use. `key` is `admin:<id>` or `conn:<connection>:<model>`. */
export type ModelOption = { key: string; label: string; model_id: string; free: boolean; enabled: boolean; /** The plan leaves it out: the backend refuses it. */ locked?: boolean; /** What it's good at (`vision`: it can see images), where the backend says. */ capabilities?: string[]; /** How much it reads, in tokens, where known. */ context?: number | null };

/** `GET /api/llm/model-options`: models grouped by who pays, Nomi's credits (`nomi`) or the
 * person's own key (`connection`). */
export type ModelGroup = {
	id: string;
	source: 'nomi' | 'connection';
	provider_id: string;
	has_logo: boolean;
	label: string;
	connection_id: string | null;
	error: 'unreachable' | null;
	models: ModelOption[];
};

/** The model a chat answers with (or the person's default). */
export type ModelChoice = { key: string; label: string; model_id: string; provider_id: string; provider_label: string; has_logo: boolean; chat_only: boolean };

export type ModelOptions = { groups: ModelGroup[]; current: ModelChoice | null };

/** `GET /api/projects`: the chosen workspace's projects, which a chat can be filed under. */
/** One project in `GET /api/projects` (the chosen workspace's), newest change first. */
export type ProjectKind = 'web' | 'presentation' | 'video';

export type ProjectSummary = {
	id: string;
	session_id: string;
	name: string;
	/** `web` (when left out), `presentation` or `video`. */
	kind?: ProjectKind;
	description: string | null;
	status: 'planning' | 'building' | 'ready' | string;
	created_at: string;
	updated_at: string;
	/** Who started it (their display name, or the start of their email). */
	created_by: string;
	open_issues: number;
	shipyard_app?: string | null;
	chats_count?: number;
	deploys_count?: number;
	files_count?: number;
	deploy_url?: string | null;
	/** Questions and approvals in its chats still waiting on the person. */
	waiting_on_you?: number;
	/** How its last publish ended. */
	last_deploy?: { status: 'ok' | 'failed'; at: string } | null;
	/** Whether the live app is answering (down after a crash with no publish since); null when not live. */
	live_status?: 'up' | 'down' | null;
};
/** `org_id` is the workspace shown, null until one is chosen; `base_domain` where apps go live. */
export type ProjectList = { org_id: string | null; projects: ProjectSummary[]; base_domain?: string | null; new_build_order?: BuildOrder };

/** `GET /api/home`: what Home's Today strip sums up (each list holds at most four). */
export type HomeSummary = {
	since: string;
	timezone: string;
	while_you_were_out: { kind: string; agent: string; title: string; detail: string; session_id: string | null; at: string }[];
	today: { id: string; run_at: string; label: string; agent: string; recurrence: string | null }[];
	plans: { kind: 'todo' | 'plan'; title: string; agent: string; done: number; total: number; session_id: string; updated_at: string }[];
	while_you_were_out_total: number;
	today_total: number;
	plans_total: number;
};

/** One notification in `GET /api/notifications` (kind: account, subscription, quota, promo, deploy, project). */
export type NotificationItem = { id: string; kind: string; title: string; body: string; link: string | null; read: boolean; created_at: string };

/** `GET /api/notifications?filter=&page=`: a page (20) of the inbox, newest first, with each filter's count. */
export type NotificationPage = {
	items: NotificationItem[];
	unread: number;
	page: number;
	pages: number;
	page_size: number;
	total: number;
	counts: { all: number; unread: number; read: number; promo: number };
};

export type RoutineRepeat = 'once' | 'daily' | 'weekdays' | 'weekly' | 'monthly';
export type RoutineRunStatus = 'queued' | 'running' | 'waiting' | 'done' | 'quiet' | 'failed' | 'stopped';
export type RoutineRun = { id: string; trigger: 'schedule' | 'test'; status: RoutineRunStatus; summary: string | null; created_at: string; finished_at: string | null };
export type Routine = {
	id: string;
	session_id: string;
	name: string;
	instruction: string;
	agent: string;
	status: 'active' | 'paused' | 'completed';
	quiet: boolean;
	repeat: RoutineRepeat;
	weekday: number | null;
	month_day: number | null;
	date: string | null;
	time: string;
	next_run_at: string;
	last_run: RoutineRun | null;
};
export type RoutineList = { timezone: string; routines: Routine[] };
export type ScheduleEntry = { routine_id: string; name: string; agent: string; at: string; run: RoutineRun | null };
export type RoutineSchedule = { timezone: string; entries: ScheduleEntry[] };
export type OpenedRoutine = { timezone: string; routine: Routine; runs: RoutineRun[] };

export type WaitingApproval = {
	session_id: string;
	message_id: string;
	chat: string | null;
	agent: string;
	agent_name: string | null;
	tool_name: string | null;
	description: string | null;
	input: unknown;
	at: string;
};
export type WaitingPublish = {
	id: string;
	project_id: string;
	project_name: string;
	environment: string;
	note: string | null;
	status: 'pending' | 'approved' | 'declined' | 'cancelled';
	requested_by: string;
	requested_by_name: string;
	decided_by_name: string | null;
	decided_at: string | null;
	publish_id: string | null;
	created_at: string;
	files: string[];
};
export type WaitingInvite = {
	code: string;
	org_id: string;
	org_name: string;
	inviter: string;
	role: string;
	projects: number;
	expires_at: string;
	created_at: string;
	project: { id: string; name: string } | null;
};
export type WaitingMove = {
	id: string;
	project_id: string;
	project_name: string;
	from_org_id: string;
	from_org_name: string;
	to_org_id: string;
	to_org_name: string;
	requested_by: string;
	requested_by_name: string;
	status: string;
	created_at: string;
	decided_at: string | null;
};
export type InboxRequests = {
	approvals: WaitingApproval[];
	publish_requests: WaitingPublish[];
	invites: WaitingInvite[];
	transfers: WaitingMove[];
	count: number;
};

/** `GET|PUT /api/notifications/preferences`: which emails the person gets. */
export type EmailPreferences = { email_account: boolean; email_promos: boolean };

/** `GET|PUT /api/profile`: the person's profile with what they've done (activity days are in their zone). */
export type ProfileDetails = {
	display_name: string | null;
	username: string | null;
	email: string;
	avatar_url: string | null;
	location: string | null;
	joined_at: string;
	plan_name: string;
	show_stats_publicly: boolean;
	show_crew_publicly: boolean;
	showcase_project_ids: string[];
	showcase_projects: { id: string; name: string; description: string | null; status: string; deploy_url: string | null; build_duration_secs: number | null }[];
	stats: {
		lifetime_tokens: number;
		peak_day_tokens: number;
		peak_day_date: string | null;
		longest_task_secs: number | null;
		longest_task_name: string | null;
		longest_streak_days: number;
		/** "1-9 Aug". */
		longest_streak_range: string | null;
		current_streak_days: number;
		best_streak_target: number;
	};
	activity: { date: string; tokens: number }[];
	/** The last 30 days. */
	top_models: { label: string; tokens: number; percentage: number }[];
	/** kind: "chats" or "projects". */
	crew_usage: { agent_id: string; name: string; count: number; kind: string }[];
};

/** `GET /api/auth/google`: how the person signs in (configured: whether this Nomi offers Google). */
export type SignInMethods = { configured: boolean; password: boolean; google_email: string | null };

/** One of the person's signed-in devices (`GET /api/devices`); `current` is the one asking. */
export type DeviceItem = {
	id: string;
	platform: string;
	name: string | null;
	brand: string | null;
	model: string | null;
	os_name: string | null;
	os_version: string | null;
	app_version: string;
	presence: string;
	last_seen_at: string;
	created_at: string;
	current: boolean;
};

/** `GET /api/usage?month=YYYY-MM`: one month of the person's usage, days in their zone. */
export type UsageMonth = {
	plan: { id: string; name: string; card_tone: string; monthly_tokens: number; custom_quota: boolean };
	month: string;
	current_month: string;
	timezone: string;
	/** What the allowance counts: Nomi's own models, cached input at a tenth. */
	tokens_used: number;
	input_tokens: number;
	output_tokens: number;
	cached_input_tokens: number;
	own_key_tokens: number;
	calls: number;
	spend_usd: number;
	by_day: { date: string; tokens: number; spend_usd: number }[];
	/** source: "nomi" or "own_key". */
	by_model: { admin_model_id: string | null; label: string; provider: string; model_id: string; source: string; tokens: number; calls: number; spend_usd: number }[];
	by_crew?: { agent_type: string | null; tokens: number; calls: number; spend_usd: number }[];
};

/** One month of a project's tokens and spend (`GET /api/projects/:id/usage`): its own chat and the chats moved into it. */
export type ProjectUsage = {
	month: string;
	current_month: string;
	timezone: string;
	/** When calls began to carry their chat; null until the first one. */
	counted_since: string | null;
	/** Every token, cached input at a tenth, whoever's key paid. */
	tokens: number;
	input_tokens: number;
	output_tokens: number;
	cached_input_tokens: number;
	/** The part of tokens sent with someone's own API key (never billed). */
	own_key_tokens: number;
	calls: number;
	spend_usd: number;
	by_model: UsageMonth['by_model'];
	/** Filled in for the project's admins only (see shows_people). */
	by_person: { user_id: string; name: string | null; tokens: number; calls: number; spend_usd: number }[];
	shows_people: boolean;
	/** Rupiah to the dollar, to show spend_usd in rupiah. */
	usd_to_idr: number;
};

/** A plan people can be on (`GET /api/plans`). */
export type PlanOffer = {
	id: string;
	slug: string;
	name: string;
	description: string;
	monthly_tokens: number;
	price_label: string;
	features: string[];
	card_tone: string;
	promo_label: string | null;
	promo_price_label: string | null;
	promo_ends_at: string | null;
	is_default: boolean;
	is_active: boolean;
	sort_order: number;
	/** A month's price in rupiah when it can be bought; null: people join its waitlist. */
	price_idr?: number | null;
	promo_price_idr?: number | null;
	monthly_pictures?: number;
	max_projects?: number | null;
	max_org_members?: number | null;
	max_custom_crew?: number | null;
	max_storage_mb?: number | null;
	custom_domain?: boolean;
};

export type PlansForUser = {
	plans: PlanOffer[];
	current_plan_id: string;
	monthly_tokens: number;
	custom_quota: boolean;
	override_until: string | null;
	/** The plans the person asked to be told about. */
	waitlist?: string[];
	/** Whether a plan with a price can be bought here (false while no payment gateway is set up). */
	checkout_available?: boolean;
};

/** A payment of the person's (`GET /api/billing/payments/:id`): pending, paid, expired, failed or cancelled. */
export type PaymentResult = { id: string; status: string; plan_name: string; amount: number; currency: string; invoice_url: string | null; period_end: string | null };
export type PlanPayment = PaymentResult & { term_months: number; created_at: string; paid_at: string | null; payment_method: string | null };
export type PlanTerm = { id: string; months: number; discount_percent: number };
export type PlanSubscription = { paid_until: string | null; auto_renew: boolean; lapsed: boolean };
export type PlanQuote = {
	term_months: number;
	base_amount: number;
	promo_discount: number;
	term_discount: number;
	coupon_discount: number;
	referral_discount: number;
	amount: number;
	coupon_code: string | null;
	referral_code: string | null;
};

/** One of the person's own provider keys (`GET /api/llm/connections`). */
export type OwnConnection = { id: string; provider_id: string; label: string; auth_type: string; kind: string; base_url: string | null; api_key_masked: string | null; created_at: string };

/** A provider Nomi can connect to (`GET /api/llm/providers`). */
export type ProviderDefinition = {
	id: string;
	name: string;
	description: string;
	has_logo: boolean;
	category: 'popular' | 'other' | 'custom';
	recommended: boolean;
	auth_type: 'api_key' | 'oauth' | 'custom_endpoint';
	kind: string;
	default_base_url: string | null;
	doc_url: string | null;
	model_count: number;
};

/** `GET /api/llm/models`: Nomi's models, and which one Koda builds with. */
export type UserModels = {
	admin_models: { id: string; label: string; provider: string; provider_label: string; model_id: string }[];
	coding: { kind: 'default' } | { kind: 'same_as_chat' } | { kind: 'admin'; admin_model_id: string };
	default_coding_model_id: string | null;
};

/** One thing the crew remembers (`GET /api/memory`); weight 0.1–5, starting at 1. */
export type MemoryItem = {
	id: string;
	content: string;
	weight: number;
	/** preference, person, routine, goal or fact. */
	kind: string;
	created_at: string;
	updated_at: string;
	uses: number;
	last_used_at: string | null;
	needs_check: boolean;
	/** The agent type whose reply it came from; null for older ones. */
	learned_by?: string | null;
};

export type DesignTasteLesson = {
	id: string;
	summary: string;
	subject: string;
	kind: string;
	created_at: string;
	direction: string | null;
	fonts: string[];
	ground: string | null;
	comment: string | null;
};

/** `GET /api/memory/profile`: the summary of the person every agent reads while it's kept. */
export type MemoryProfileData = { text: string; tokens: number; updated_at: string | null };

/** `GET /api/connections`: Google (the services granted) and Hevy, as connected now. */
export type ConnectionsOverview = {
	google: { configured: boolean; email: string | null; services: string[] };
	hevy: { provider: string; account_name: string | null; connected_at: string; last_used_at: string | null } | null;
};

/** `GET /api/connections/github`: oauth says whether "Connect GitHub" can sign in on GitHub. */
export type GithubStatus = { oauth: boolean; connection: { login: string; kind: string; created_at: string; last_used_at: string | null } | null };

/** One version of the personality Nomi speaks with (`GET /api/personality/history`), newest first. */
export type PersonalityVersion = { version: number; description: string; created_at: string; is_current: boolean };

/** One member of a workspace (`GET /api/orgs/:id`), owners first. */
export type OrgMember = { user_id: string; name: string; email: string | null; avatar_url: string | null; role: OrgRole; joined_at: string };
/** An invite still open; only owners and admins see these. */
export type OrgInvite = { code: string; email: string | null; role: OrgRole; created_at: string; expires_at: string };
export type OrgDetail = { id: string; name: string; my_role: OrgRole; me: string; members: OrgMember[]; invites: OrgInvite[] };

export type BrandingThemeMode = 'system' | 'light' | 'dark';

export type ProjectSeo = {
	title: string | null;
	description: string | null;
	og_title: string | null;
	og_description: string | null;
	og_image_url: string | null;
	twitter_card: 'summary_large_image' | 'summary' | string;
	favicon_url?: string | null;
	branding_theme?: BrandingThemeMode | string;
	branding_accent?: string | null;
	show_nomi_badge?: boolean;
};

export type ProjectSeoInput = {
	title?: string;
	description?: string;
	og_title?: string;
	og_description?: string;
	og_image_url?: string;
	twitter_card?: 'summary_large_image' | 'summary';
	favicon_url?: string;
	branding_theme?: BrandingThemeMode;
	branding_accent?: string;
	show_nomi_badge?: boolean;
};

export type ProjectBrandingResponse = ProjectSeo & {
	can_hide_badge: boolean;
	plan_slug: string;
	plan_name: string;
};

/** `GET /api/projects/:id`: one project, its files and its chat. */
export type ProjectDetail = {
	id: string;
	name: string;
	/** `web` (when left out), `presentation` or `video`: which screen opens it. */
	kind?: ProjectKind;
	description: string | null;
	plan: string | null;
	status: 'planning' | 'building' | 'ready' | string;
	/** sveltekit, react, vue, astro or static. */
	stack: string;
	/** Goes up on every file change. */
	files_version: number;
	/** The version people see (one per crew reply that changed the files). */
	version?: number;
	files: { path: string; content_type: string; size_bytes: number }[];
	session_id: string;
	org_id: string;
	org_name: string;
	open_issues: number;
	backend: string;
	seo?: ProjectSeo;
	build_order?: BuildOrder;
	chat_mode?: BuildMode;
	away_since?: string | null;
};

/** One publish of a project (`GET /api/projects/:id/deploy`), newest first. */
export type PublishRow = {
	id: string;
	environment: string;
	status: 'running' | 'succeeded' | 'failed' | string;
	url: string | null;
	error: string | null;
	version: number;
	rollback_of: string | null;
	rollback_of_version: number | null;
	can_roll_back: boolean;
	created_by: string | null;
	started_by_agent: string | null;
	created_at: string;
	finished_at: string | null;
	is_live: boolean;
	/** The step a running publish is at, where its host says (`publishes[].step`). */
	step?: string | null;
	/** Where a failed publish stopped and what it printed (`publishes[].failure`), where the backend kept it. */
	failure?: PublishFailure | null;
};
/** A failed publish's detail: the step it stopped at, its message and the log's last lines. */
export type PublishFailure = {
	service?: string;
	deployment_id?: string;
	step?: string | null;
	phase?: string | null;
	message?: string | null;
	tail?: string[] | null;
	runtime_logs?: string[] | null;
};
/** `GET /api/projects/:id/deploy`: whether this Nomi can publish, the publishes, what's waiting to go live. */
export type DeployOverview = {
	available: boolean;
	/** `postgres` or `sqlite` for an app with a database of its own; `none` otherwise. */
	database?: string;
	role: string;
	url: string | null;
	publishes: PublishRow[];
	/** The app's backend being made, or a publish being prepared (`state: 'preparing'`), before the publish has a row. */
	backend_setup: { message?: string; state?: string; started_at?: string | null } | null;
	unpublished_changes: number | null;
};

/** `GET /api/projects/:id/hosting`: where the published app, its Relay and that Relay's functions run. */
export type HostingMap = {
	app: { name: string; url: string | null; region: string | null; host: string; version: number; domains: { hostname: string; ready: boolean }[] } | null;
	relay: { url: string | null; region: string | null; state: string } | null;
	functions: { url: string | null; region: string | null; names: string[] | null } | null;
};

/**
 * `GET /api/projects/:id/sandbox`: where the project runs (`sandbox` or `browser`), whether the
 * sandbox may be used now, and its phase. The preview address (only while running) holds a secret.
 */
export type SandboxStatus = {
	runtime: string;
	available: boolean;
	unavailable_reason?: 'disabled' | 'rollout' | 'allowance_exceeded' | 'cooling_down' | null;
	state: string;
	phase: 'idle' | 'waking' | 'running' | 'stopping' | 'stopped' | 'error';
	preview_url: string | null;
	/** Opens a private preview on its own host; the server turns it into the address and keeps it. */
	preview_grant?: string | null;
	error: string | null;
	/** False while the crew hasn't finished a first build: nothing is started until it has. */
	preview_ready?: boolean;
	starter?: boolean;
	preview_version?: number | null;
	preview_ok?: boolean | null;
};
/** `GET /api/projects/:id/sandbox/logs?offset=`: the dev server's output from `offset` on. */
export type SandboxLogs = { text: string; next_offset: number };

/** `GET /api/projects/:id/domain`: the app's own address, null until its first publish. */
export type ProjectDomain = { hostname: string | null; subdomain: string | null; url: string | null; can_edit: boolean; base_domain: string | null; pending_hostname: string | null };
/** What the hosting says about a name (`/domain/check`, or a refused change). */
export type DomainAnswer = { available: boolean; reason?: string; message?: string; suggestions?: string[] };

/** Shipyard's measures of a published app (`/deploy/metrics?range=`), passed through by the backend. */
export type MetricsRange = '1h' | '24h' | '7d';
export type MetricsCounters = { visitors: number | null; requests: number | null; errors_5xx: number | null; errors_4xx: number | null; p50_ms: number | null; p95_ms: number | null };
export type MetricsBucket = MetricsCounters & { at: string };
export type ProjectMetrics = {
	range: MetricsRange;
	step: string;
	buckets: MetricsBucket[];
	totals: MetricsCounters;
	previous_totals: MetricsCounters;
	/** Where a site's visits came from (shares of 1), from the script a publish puts in its pages; null until reported. */
	sources?: { name: string; share: number }[] | null;
	/** Forms sent on the site in the range; null until reported. */
	form_sends?: number | null;
	/** The share of 5-minute looks that got an answer, and since the first look; null until looked at. */
	uptime?: { share: number; since: string } | null;
	/** Total page views reported by the live analytics beacon. */
	pageviews?: number | null;
	/** Unique browser sessions reported by the live analytics beacon. */
	unique_visitors?: number | null;
	/** Top visited paths on the live app. */
	top_pages?: { path: string; views: number }[] | null;
	/** Total uncaught client JS errors / unhandled rejections in range. */
	client_error_count?: number | null;
	/** Grouped client-side runtime errors for observability. */
	client_errors?: { message: string; path: string | null; count: number; last_seen: string }[] | null;
	/** 95th percentile browser page-load duration in ms. */
	p95_load_ms?: number | null;
};
/** One container of the running app (`/deploy/usage`): its stats now, null when not measured. */
export type ContainerUsage = {
	service: string;
	container_id: string;
	stats: { cpu_percent: number; memory_usage_bytes: number; memory_limit_bytes: number; memory_percent: number; net_rx_bytes: number; net_tx_bytes: number } | null;
};

/** A project's database table (`/database/tables`); the row count is Postgres' estimate, -1 before it's known. */
export type DatabaseTable = { schema: string; name: string; rows_estimate: number; /** Its primary key's columns; rows are edited by them. */ primary_key?: string[] };
/** What reading the database answered (`/database/query`). */
export type QueryResult = { columns: string[]; rows: unknown[][]; truncated: boolean; rows_affected: number | null; took_ms: number };

export type RelayRule = 'anyone' | 'signed_in' | 'owner' | 'service';
export type RelayColumn = { name: string; type: string; nullable: boolean };
export type RelayPolicy = { name: string; command: string; using: string | null; check: string | null };
export type RelayTable = { name: string; rls_enabled: boolean; columns: RelayColumn[]; policies: RelayPolicy[] };
export type RelayBucket = { name: string; public: boolean; read: RelayRule; write: RelayRule; max_size_mb: number; types: string[] };
export type RelayFunctionSetting = { auth: 'required' | 'public'; timeout: number; schedule?: string | null };
export type RelayFunctions = { version: number; functions: Record<string, RelayFunctionSetting> };
export type RelayAuth = {
	methods: string[];
	oidc?: { id: string; issuer: string; client_id: string }[];
	redirect_urls?: string[];
	session_ttl_days?: number;
	smtp?: { host: string; port: number; from: string } | null;
	missing_secrets: string[];
};
export type RelaySetup = { state: 'creating' | 'waking' | 'sleeping' | 'failed'; step: string | null; error: string | null };
export type RelayReady = {
	backend: 'relay';
	url: string;
	anon_key: string;
	tables: RelayTable[];
	buckets: RelayBucket[];
	realtime: string[];
	functions: RelayFunctions | null;
	auth: RelayAuth;
};
export type RelayOverview = { backend: 'drizzle' } | { backend: 'relay'; setup: RelaySetup } | RelayReady;

/** Someone in the project's workspace and their place on the project (`GET /api/projects/:id/members`). */
export type ProjectPerson = { user_id: string; name: string; email: string | null; avatar_url: string | null; org_role: OrgRole; project_role: 'admin' | 'member' | 'viewer' | null; is_owner: boolean; added_at: string | null };
/** `org`: everyone in the workspace opens it; `members`: only the people added. */
export type ProjectMembers = { access: 'org' | 'members'; my_role: string; me: string; people: ProjectPerson[] };
/** An environment variable's name, never its value (`GET /api/projects/:id/secrets`). */
export type ProjectSecrets = { secrets: { name: string; updated_at: string; updated_by_name: string | null }[]; can_edit: boolean };

/** `GET /api/projects/:id/export`: what an export holds (variables by name only). */
export type ExportSummary = { name: string; files: number; bytes: number; database: 'postgres' | 'sqlite' | 'none' | string; env: string[] };
/** One uploaded screenshot for a project's showcase page. */
export type ShowcaseScreenshot = { id: string; url: string; alt: string | null };
/** `GET /api/projects/:id/showcase`: whether the live app is on show in the community + showcase metadata. */
export type ProjectShowcase = {
	showcase: boolean;
	blurb: string | null;
	url: string | null;
	can_edit: boolean;
	remixable?: boolean;
	name?: string;
	subtitle?: string | null;
	category?: string;
	description?: string | null;
	screenshots?: ShowcaseScreenshot[];
	profile_url?: string | null;
};
export type ProjectShowcaseUpdateInput = {
	showcase: boolean;
	blurb?: string | null;
	remixable?: boolean;
	name?: string | null;
	subtitle?: string | null;
	category?: string | null;
	description?: string | null;
};
/** One public app in `GET /api/showcase`. */
export type ShowcaseApp = { id: string; name: string; blurb: string | null; url: string; stack: string; team: string | null; category?: string; thumbnail?: string | null; remixable?: boolean; showcased_at: string };

export type SeoAuditCheckStatus = 'pass' | 'warn' | 'fail' | 'info';
export type SeoAuditCheck = {
	id: string;
	title: string;
	group: 'seo' | 'accessibility' | 'performance' | 'best_practices' | string;
	severity: 'critical' | 'high' | 'medium' | 'low' | string;
	status: SeoAuditCheckStatus;
	summary: string;
	recommendation: string | null;
	fix_prompt: string | null;
};
export type SeoAuditRun = {
	id: string;
	audit_type: 'quick' | 'standard' | 'comprehensive' | string;
	code_version: number;
	published_version: number | null;
	performance_score: number | null;
	accessibility_score: number | null;
	best_practices_score: number | null;
	seo_score: number | null;
	checks_total: number;
	checks_passed: number;
	checks_warned: number;
	checks_failed: number;
	changes_summary: string;
	checks: SeoAuditCheck[];
	created_at: string;
};
export type SeoAutopilotSettings = {
	quick_audit_enabled: boolean;
	standard_audit_enabled: boolean;
	comprehensive_audit_enabled: boolean;
	auto_fix_mode: 'off' | 'critical_high' | 'all' | string;
	auto_publish_fixes: boolean;
};
export type ProjectSeoAuditOverview = {
	latest: SeoAuditRun | null;
	history: SeoAuditRun[];
	autopilot: SeoAutopilotSettings;
	can_use_paid_audits: boolean;
	plan_slug: string;
	plan_name: string;
};

export type ProjectMediaCategory = 'folder' | 'image' | 'document' | 'media' | 'other';
export type ProjectMediaItem = {
	id: string;
	folder: string;
	name: string;
	is_folder: boolean;
	content_type: string;
	category: ProjectMediaCategory | string;
	size_bytes: number;
	public_url: string | null;
	created_at: string;
};
export type ProjectMediaList = {
	folder: string;
	items: ProjectMediaItem[];
	total_bytes: number;
	count: number;
	max_file_bytes?: number;
};

export type EmailDnsRecord = { record_type: string; host: string; value: string };
export type EmailIdentity = {
	id: string;
	kind: 'address' | 'domain' | string;
	value: string;
	status: 'pending' | 'verified' | 'failed' | string;
	dns_records: EmailDnsRecord[];
	verified_at: string | null;
	created_at: string;
};
export type ProjectEmailMessage = {
	id: string;
	from_address: string;
	to_address: string;
	subject: string;
	status: 'queued' | 'delivered' | 'bounced' | 'complained' | 'suppressed' | 'failed' | string;
	error_reason: string | null;
	created_at: string;
};
export type EmailSuppression = {
	id: string;
	email: string;
	reason: 'manual' | 'hard_bounce' | 'spam_complaint' | 'unsubscribe' | string;
	created_at: string;
};
export type SendingReputation = {
	sent: number;
	delivered: number;
	bounced: number;
	complained: number;
	delivery_rate: number;
	bounce_rate: number;
	complaint_rate: number;
};
export type ProjectEmailOverview = {
	identities: EmailIdentity[];
	messages: ProjectEmailMessage[];
	suppressions: EmailSuppression[];
	reputation: SendingReputation;
};

export type AnalyticsRangeKey = '24h' | '7d' | '30d' | '90d';
export type AnalyticsSeriesPoint = {
	timestamp: string;
	label: string;
	visitors: number;
	pageviews: number;
	bounce_rate: number;
	avg_duration_secs: number;
};
export type AnalyticsPageRow = { path: string; views: number; visitors: number };
export type AnalyticsReferrerRow = { name: string; visitors: number; share: number };
export type ProjectAnalyticsOverview = {
	range: AnalyticsRangeKey | string;
	visitors: number;
	pageviews: number;
	bounce_rate: number;
	avg_duration_secs: number;
	series: AnalyticsSeriesPoint[];
	pages: AnalyticsPageRow[];
	referrers: AnalyticsReferrerRow[];
	can_use_extended_ranges: boolean;
	plan_slug: string;
	plan_name: string;
};

// ── Issues (`GET /api/projects/:id/board`, the old app's IssueBoard) ─────────────────────────────
export type IssueKind = 'task' | 'enhancement' | 'bug';
export type IssueSeverity = 'low' | 'medium' | 'high' | 'critical';
export type ProjectIssue = {
	number: number;
	title: string;
	kind: IssueKind;
	severity: IssueSeverity;
	status: 'open' | 'closed';
	column_id: string | null;
	position: number;
	/** Dates as YYYY-MM-DD. */
	due_on: string | null;
	points: number | null;
	/** The crew member's agent type ("coding") working it, or who will once it's picked up. */
	crew_agent: string;
	assigned_by_agent: string | null;
	/** What the crew is doing with it; null until it reaches Ready to dev. */
	crew_state: 'queued' | 'working' | 'done' | 'failed' | null;
	/** The issue's own chat, once the crew picked it up. */
	session_id: string | null;
};
/** Backlog, Ready to dev, Done and Closed every project has (fixed); the rest are the project's own. */
export type BoardColumn = { id: string; name: string; position: number; fixed: 'backlog' | 'ready' | 'done' | 'closed' | null; issues: ProjectIssue[] };
export type IssueBoard = { columns: BoardColumn[] };

export type RoadmapInitiativeStatus = 'draft' | 'in_progress' | 'completed' | 'archived';
export type RoadmapMilestoneStatus = 'not_started' | 'in_progress' | 'completed';

export type RoadmapMilestone = {
	id: string;
	initiative_id: string;
	title: string;
	status: RoadmapMilestoneStatus;
	position: number;
	created_at: string;
	updated_at: string;
};

export type RoadmapInitiative = {
	id: string;
	title: string;
	status: RoadmapInitiativeStatus;
	product_notes: string;
	engineering_notes: string;
	position: number;
	completed_count: number;
	total_count: number;
	milestones: RoadmapMilestone[];
	created_at: string;
	updated_at: string;
};

export type ProjectRoadmapOverview = {
	initiatives: RoadmapInitiative[];
};

export type PersonalizeScope = 'personal' | 'organization' | 'app';

export type PersonalizeScopeState = {
	content: string;
	updated_at: string | null;
};

export type ProjectPersonalizeOverview = {
	personal: PersonalizeScopeState;
	organization: PersonalizeScopeState;
	app: PersonalizeScopeState;
	max_chars: number;
	can_edit_personalize: boolean;
	plan_slug: string;
	plan_name: string;
};

export type MemoryDocScope = 'app' | 'organization';

export type MemoryDocRecord = {
	id: string;
	scope: MemoryDocScope;
	filename: string;
	content: string;
	line_count: number;
	updated_at: string;
};

export type ProjectMemoryDocsOverview = {
	docs: MemoryDocRecord[];
	max_lines: number;
};

export type MemoryDocRevision = {
	id: string;
	document_id: string;
	content: string;
	line_count: number;
	created_at: string;
};

export type ProjectSkillTarget = 'all' | 'koda' | 'sora' | 'dana' | 'kala';

export type ProjectSkillRecord = {
	id: string;
	slug: string;
	name: string;
	description: string;
	target_agent: ProjectSkillTarget;
	instructions: string;
	enabled: boolean;
	created_at: string;
	updated_at: string;
};

export type ProjectSkillsOverview = {
	skills: ProjectSkillRecord[];
};

export type ProjectAnalyticsMode = 'on' | 'gdpr' | 'off';

export type ProjectNotificationPrefs = {
	deploy_alerts: boolean;
	crew_questions: boolean;
	seo_audit_alerts: boolean;
};

export type ProjectGeneralSettings = {
	id: string;
	name: string;
	slug: string;
	show_nomi_badge: boolean;
	can_hide_badge: boolean;
	analytics_mode: ProjectAnalyticsMode;
	notification_prefs: ProjectNotificationPrefs;
	plan_slug: string;
	plan_name: string;
};
