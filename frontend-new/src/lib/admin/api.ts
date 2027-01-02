// The admin API's answers, as the backend serializes them (backend/crates/nomi-server/src/routes:
// admin_*.rs, plans.rs, notifications.rs, maintenance.rs, llm_models.rs, provider_connections.rs,
// settings.rs, tools.rs, dynamic_agents.rs, support.rs, deploy.rs). Dates are RFC 3339 strings.

/** What went wrong with a call: the status, the backend's own words, its code when it gave one. */
export type Problem = { status: number; message: string; code?: string; room?: number; models?: string[] };

// Overview, usage and live agents (admin_dashboard.rs, admin_usage.rs) ------------------------------

export type Dashboard = {
	total_users: number;
	tokens_today: number;
	tokens_all_time: number;
	running_agents: number;
	sandbox: { running: number; starting: number; error: number; minutes_this_month: number };
};

export type HowBusy = {
	first_word_seconds: { half: number | null; slowest: number | null };
	waiting: { lane: string; people: number; longest_seconds: number }[];
	refused: { provider: string; refused: number }[];
	sandboxes: { free: number; in_use: number; waiting: number };
	connections: { in_use: number; most: number };
};

export type AdminUsage = {
	month: string;
	current_month: string;
	chat: { tokens: number; input_tokens: number; output_tokens: number; cached_input_tokens: number; own_key_tokens: number; calls: number; people: number; spend_usd: number };
	embedding: { tokens: number; calls: number; estimated_calls: number };
	by_day: { date: string; chat_tokens: number; embedding_tokens: number }[];
	models: {
		admin_model_id: string | null;
		label: string;
		deleted: boolean;
		provider: string;
		model_id: string;
		source: 'nomi' | 'own_key' | string;
		input_tokens: number;
		output_tokens: number;
		cached_input_tokens: number;
		tokens: number;
		calls: number;
		people: number;
		spend_usd: number;
	}[];
	embedding_models: { provider: string; model_id: string; tokens: number; calls: number; estimated_calls: number; people: number; current: boolean }[];
	sandbox_minutes: { user_id: string; email: string | null; minutes: number }[];
};

export type RunningAgent = {
	agent_session_id: string;
	session_id: string;
	agent_type: string;
	agent_display_name: string;
	channel: string;
	started_at: string;
	last_activity_at: string;
	current_phase: string;
	current_phase_detail: string | null;
};

export type AgentsResponse = { users: { user_id: string; label: string; agents: RunningAgent[] }[] };

export type AgentEvent = {
	id: string;
	session_id: string | null;
	agent_session_id: string | null;
	agent_type: string | null;
	agent_display_name: string | null;
	event_type: string;
	created_at: string;
	tool_name: string | null;
	is_error: boolean | null;
};

/** What `/api/admin/agents/ws` sends (relayed at /admin/agents/ws). */
export type AgentFrame =
	| { kind: 'AgentSessionStarted'; agent_session_id: string; session_id: string; agent_type: string; agent_display_name: string; channel: string; sender_label: string }
	| { kind: 'AgentSessionEnded'; agent_session_id: string; session_id: string; reason: string }
	| { kind: 'AgentPhaseChanged'; agent_session_id: string; session_id: string; phase: string; detail: string | null };

// Users and access (admin_users.rs, admin_access.rs, plans.rs) ---------------------------------------

export type UserSummary = {
	id: string;
	email: string;
	is_platform_admin: boolean;
	is_staff: boolean;
	org_count: number;
	plan_name: string;
	custom_quota: boolean;
	monthly_tokens: number;
	tokens_used: number;
};

export type UserList = { users: UserSummary[]; total: number };

export type PermissionGrant = {
	id: string;
	scope_type: 'admin' | 'org' | string;
	org_id: string | null;
	org_name: string | null;
	resource: string;
	actions: string[];
	created_at: string;
};

export type Membership = { org_id: string; org_name: string; role: 'owner' | 'admin' | 'member' | string };

export type UserDetail = {
	id: string;
	email: string;
	created_at: string;
	is_platform_admin: boolean;
	display_name: string | null;
	username: string | null;
	plan_name: string;
	custom_quota: boolean;
	monthly_tokens: number;
	tokens_used: number;
	tokens_all_time: number;
	project_count: number;
	permissions: PermissionGrant[];
	memberships: Membership[];
};

export type AdminUserProject = {
	id: string;
	name: string;
	description: string | null;
	status: string;
	runtime: string;
	workspace: string | null;
	created_at: string;
	updated_at: string;
	sandbox_phase: SandboxPhase | null;
	sandbox_records: number;
	open_issues: number;
	issues: number;
	file_count: number;
	storage_bytes: number;
};

export type AdminUserModel = {
	id: string;
	label: string;
	provider: string;
	model_id: string | null;
	in_use: boolean;
	status: 'ok' | 'balance_empty' | 'rejected' | string;
	created_at: string | null;
};

export type StorageCategory = 'project' | 'asset' | 'design_artifact';

export type StorageFileItem = {
	category: StorageCategory | string;
	name: string;
	path: string;
	storage_key: string;
	source: 'project_store' | 'blob_store' | 'design_artifact_db' | string;
	content_type: string;
	size_bytes: number;
	project_id: string | null;
	project_name: string | null;
	updated_at: string | null;
};

export type UserStorage = {
	backend: 's3' | 'disk' | string;
	bucket: string | null;
	total_files: number;
	total_bytes: number;
	counts: {
		project: number;
		asset: number;
		design_artifact: number;
	};
	items: StorageFileItem[];
};

export type AdminOrg = { id: string; name: string };

/** The model a plan runs each kind of work on; null is the one set for everyone. */
export type PlanModels = {
	chat: string | null;
	files: string | null;
	coding: string | null;
	design: string | null;
	design_pictures: string | null;
	/** A picture service's model, not one of the chat models. */
	make_pictures: string | null;
};

export type Plan = {
	id: string;
	slug: string;
	name: string;
	description: string;
	monthly_tokens: number;
	price_label: string;
	price_idr: number | null;
	features: string[];
	card_tone: string;
	promo_label: string | null;
	promo_price_label: string | null;
	promo_price_idr: number | null;
	promo_ends_at: string | null;
	is_default: boolean;
	is_active: boolean;
	sort_order: number;
	monthly_pictures?: number;
	max_projects?: number | null;
	max_orgs?: number | null;
	max_org_members?: number | null;
	max_custom_crew?: number | null;
	max_storage_mb?: number | null;
	custom_domain?: boolean;
	sandbox_size?: string | null;
	all_models?: boolean;
	model_ids?: string[];
	models?: PlanModels;
};

export type AdminPlan = Plan & { subscribers: number };

export type Subscription = {
	plan: Plan;
	quota_override: number | null;
	override_until: string | null;
	note: string | null;
	monthly_tokens: number;
	month: string;
	tokens_used: number;
	history: { plan_name: string; quota_override: number | null; override_until: string | null; note: string | null; changed_by_email: string | null; created_at: string }[];
};

// Notifications and maintenance --------------------------------------------------------------------

export type Broadcast = { id: string; title: string; body: string; link: string | null; audience: string; recipients: number; read: number; created_at: string };

export type Maintenance = { enabled: boolean; message: string; until: string | null; updated_at: string };

// Models and providers (llm_models.rs, provider_connections.rs, settings.rs) -----------------------

export type AdminModel = {
	id: string;
	label: string;
	provider: string;
	model_id: string;
	base_url: string | null;
	is_default: boolean;
	/** The model's own key, masked ("...abcd"); "" when it has none. Never the key. */
	api_key_masked: string;
	connection_id: string | null;
	connection_label: string | null;
	input_usd_per_mtok: number | null;
	output_usd_per_mtok: number | null;
	cached_input_usd_per_mtok: number | null;
	is_files_model: boolean;
	is_coding_model: boolean;
	is_design_model: boolean;
	is_design_pictures_model: boolean;
	media_inputs: string[] | null;
	media_support: string[];
	enabled: boolean;
};

export type PictureTest = { result: 'reads' | 'cannot_read' | 'no_answer' | 'connection_cannot_send' | 'failed'; said: string | null };

export type CatalogProvider = {
	id: string;
	name: string;
	description: string;
	icon: string;
	has_logo: boolean;
	category: 'popular' | 'other' | 'custom';
	recommended: boolean;
	auth_type: 'api_key' | 'oauth' | 'custom_endpoint';
	kind: string;
	default_base_url: string | null;
	doc_url: string | null;
	model_count: number;
};

export type Connection = {
	id: string;
	provider_id: string;
	label: string;
	auth_type: 'api_key' | 'custom_endpoint' | string;
	kind: string;
	base_url: string | null;
	header_names: string[];
	api_key_masked: string | null;
	created_at: string;
	models_in_use: string[];
};

export type FetchedModel = { id: string; label: string | null };

export type EmbeddingSettings = { provider: string; model_id: string; base_url: string | null; api_key_masked: string; connection_id?: string | null; connection_label?: string | null };

// Tools (tools.rs) -------------------------------------------------------------------------------

export type KeySource = 'saved' | 'env' | 'missing';

export type WebSearchSettings = {
	provider: 'tavily' | 'serper' | 'brave' | 'searxng';
	max_results: number;
	max_results_limit: number;
	base_url: string | null;
	providers: { id: string; needs_key: boolean; env_var: string; key_source: KeySource }[];
};

export type ReadPageSettings = { max_chars: number };

export type SpeakSettings = {
	voice_id: string;
	voice_name: string | null;
	model_id: string;
	stability: number;
	similarity_boost: number;
	style: number;
	use_speaker_boost: boolean;
	speed: number;
	output_format: string;
	output_formats: string[];
	max_chars: number;
	max_chars_limit: number;
	key_source: KeySource;
	env_var: string;
	models: { model_id: string; name: string }[];
};

export type PictureSettings = { model: string; models: { id: string; name: string }[]; key_source: KeySource; env_var: string };

export type ToolEntry = {
	name: string;
	description: string;
	enabled: boolean;
	required: boolean;
	agent_only: boolean;
	configurable: boolean;
	ready: boolean;
	used_by: string[];
	settings: unknown;
};

export type ToolGroup = { key: string; kind: 'crew' | 'agent' | 'custom'; label: string; tools: ToolEntry[] };

export type SearchTest = { ok: boolean; provider: string; results: { title: string; url: string; snippet: string }[]; error: string | null };

export type VoiceOptions = {
	voices: { voice_id: string; name: string; category: string | null; description: string | null; preview_url: string | null }[];
	models: { model_id: string; name: string }[];
};

// Custom agents (dynamic_agents.rs) ----------------------------------------------------------------

export type DynamicAgent = {
	id: string;
	name: string;
	system_prompt: string;
	intent_label: string;
	intent_description: string;
	granted_tools: string[];
	supports_todos: boolean;
	supports_plans: boolean;
	can_delegate: boolean;
	is_active: boolean;
	shape: string;
	tone: string;
	motion: string;
};

export type SoulGroupId = 'core' | 'sub-agents' | 'agents';
export type SoulSource = 'seed' | 'disk' | 's3';

export type AdminSoulListItem = {
	id: string;
	group: SoulGroupId;
	slug: string;
	name: string;
	agent_type: string | null;
	description: string;
	remixable: boolean;
	variables: string[];
	customized: boolean;
	source: SoulSource;
	current_version: number;
	updated_at: string;
};

export type AdminSoulGroupView = {
	id: SoulGroupId;
	items: AdminSoulListItem[];
};

export type AdminSoulsListResponse = {
	s3_enabled: boolean;
	disk_dir: string;
	groups: AdminSoulGroupView[];
};

export type AdminSoulVersion = {
	version: number;
	raw_markdown: string;
	updated_by: string | null;
	created_at: string;
};

export type AdminSoulDetail = {
	id: string;
	group: SoulGroupId;
	slug: string;
	name: string;
	agent_type: string | null;
	description: string;
	remixable: boolean;
	variables: string[];
	customized: boolean;
	source: SoulSource;
	raw_markdown: string;
	body: string;
	default_markdown: string;
	current_version: number;
	updated_at: string;
	versions: AdminSoulVersion[];
};

// Support (support.rs) ---------------------------------------------------------------------------

export type Article = { id: string; title: string; body: string; tags: string[]; published: boolean; in_docs: boolean; slug: string; section: string; language: 'en' | 'id'; created_at: string; updated_at: string };

export type Draft = { id: string; question: string; title: string; body: string; status: string; times_asked: number; last_asked_at: string; article_id: string | null; created_at: string };

export type SupportKey = { id: string; name: string; prefix: string; product_name: string; created_at: string; last_used_at: string | null; revoked_at: string | null };

export type ReportReason = 'spam' | 'abuse' | 'personal_info' | 'illegal' | 'other';
export type AppReport = { id: string; share_id: string; project_id: string; project: string; reason: ReportReason; open: boolean; created_at: string };

export type AskedQuestion = { id: string; question: string; answer: string; answered: boolean; customer: string | null; key_name: string | null; gen_ui_enabled?: boolean; created_at: string };

// Configuration and payment (admin_configuration.rs, admin_payment.rs) ----------------------------

export type ConfigField = {
	name: string;
	env: string | null;
	kind: 'text' | 'number' | 'secret' | 'choice' | 'domain';
	choices?: string[];
	/** The saved value, else the environment's; always null for a secret. */
	value: string | null;
	set: boolean;
	source: 'saved' | 'environment' | 'none';
};

export type ConfigSection = { name: string; fields: ConfigField[] };

export type Configuration = { sections: ConfigSection[]; can_manage: boolean };

export type SharedDevRelayStatus = {
	shipyard_configured: boolean;
	images_configured: boolean;
	can_provision: boolean;
	state: 'not_provisioned' | 'creating' | 'ready' | 'failed';
	url: string | null;
	version: string | null;
	shipyard_org: string;
	shipyard_app: string;
	step: string | null;
	error: string | null;
	updated_at: string | null;
};

export type SharedProductionRelayStatus = {
	google_configured: boolean;
	database_configured: boolean;
	images_configured: boolean;
	can_provision: boolean;
	state: 'not_provisioned' | 'creating' | 'ready' | 'failed';
	url: string | null;
	version: string | null;
	step: string | null;
	error: string | null;
	updated_at: string | null;
	projects: number;
};

export type GoogleSetupStep = 'address' | 'builds' | 'registry' | 'database' | 'relay';

export type GoogleSetupStatus = {
	google_configured: boolean;
	cloudflare_configured: boolean;
	relay_images_configured: boolean;
	needs_registry_key: boolean;
	database_configured: boolean;
	project: string | null;
	region: string | null;
	allow_command: string | null;
	revoke_command: string | null;
	state: 'not_started' | 'running' | 'ready' | 'failed';
	step: GoogleSetupStep | null;
	error: string | null;
	updated_at: string | null;
};

export type ShipyardBuilderStatus = {
	configured: boolean;
	shipyard_available: boolean;
	url: string | null;
};

export type HostingCheckPart = 'run' | 'build' | 'registry' | 'database' | 'relay' | 'address';
export type HostingCheck = { part: HostingCheckPart; ok: boolean; message: string };
export type TestResult = { success: boolean; message: string; checks?: HostingCheck[] };

export type SandboxTestStep = 'create' | 'start' | 'command' | 'packages';
export type SandboxTestReason =
	| 'not_set_up'
	| 'refused'
	| 'billing'
	| 'no_room'
	| 'rate_limited'
	| 'unreachable'
	| 'too_slow'
	| 'command_failed'
	| 'other';
export type SandboxTestResult = TestResult & {
	provider?: string;
	step?: SandboxTestStep | null;
	reason?: SandboxTestReason | null;
	said?: string | null;
	missing?: string[];
	left_behind?: string | null;
};

// Integrations: Shipyard (deploy.rs, admin_shipyard.rs) ------------------------------------------

export type ShipyardStatus = {
	configured: boolean;
	can_reveal: boolean;
	webhook_url: string | null;
	webhook_registered: boolean | null;
	webhook_enabled: boolean | null;
	webhook_target: string | null;
	webhook_from_env: boolean;
	registered_at: string | null;
	last_event_at: string | null;
};

export type ShipyardApp = {
	org_id: string;
	org_name: string;
	key: string;
	name: string;
	environments: string[];
	project: { id: string; name: string; session_id: string } | null;
};

export type AppsOverview = { apps: ShipyardApp[]; candidates: { org_id: string; projects: { id: string; name: string }[] }[]; errors: string[] };

export type WebhookEndpoint = { id: string; url: string; events: string[]; enabled: boolean; org: string | null; created_at: string };

export type Delivery = {
	id: string;
	event_id: string;
	event_type: string;
	status: string;
	attempts: number;
	last_status_code: number | null;
	last_error: string | null;
	created_at: string;
	delivered_at: string | null;
};

export type SyncedOrg = { id: string; name: string; synced_at: string | null; projects: number; published: number };

export type AppDetail = {
	key: string;
	dev_database: boolean;
	environments: {
		environment: string;
		services: { name: string; type: string; status: string; replicas: number; running: number; urls: string[] }[];
		last_publish: { status: string; urls: string[]; created_at: string } | null;
	}[];
};

export type AppSecret = { ref: string; name: string; kind: string; environment: string | null; used_by: string[]; updated_at: string };

export type ReceivedEvent = {
	id: string;
	type: string;
	project_id: string | null;
	project_name: string | null;
	environment: string | null;
	service: string | null;
	created_at: string;
	received_at: string;
};

export type EventFeed = { events: ReceivedEvent[]; page: number; pages: number; total: number; types: unknown };

// Built-in crew, projects, sandboxes and billing (admin_crew.rs, admin_projects.rs, admin_billing.rs) --

/** A built-in crew member, switched on or off for everyone. Nomi is `locked` (always on). */
export type AdminCrewMember = { agent_type: string; name: string; role: string; enabled: boolean; locked: boolean };

export type SandboxPhase = 'running' | 'waking' | 'stopping' | 'stopped' | 'idle' | 'error';

export type AdminOrganization = {
	id: string;
	name: string;
	is_personal: boolean;
	owner_email: string | null;
	member_count: number;
	project_count: number;
	created_at: string;
};

export type AdminOrganizationList = { organizations: AdminOrganization[]; total: number };

export type AdminProject = {
	id: string;
	org_id: string;
	name: string;
	owner_email: string | null;
	workspace: string | null;
	runtime: string;
	created_at: string;
	sandbox_phase: SandboxPhase | null;
	sandbox_records: number;
	open_issues: number;
	issues: number;
};

/** A published app's own database, as the backend lists it: never its addresses. */
export type AppDatabase = {
	project_id: string;
	project_name: string;
	environment: string;
	resource: string;
	created_at: string;
	checked_at: string;
};

/** How publishing is doing (admin_app_operations.rs). */
export type AppOperations = {
	limits: { max_apps: number; publishes_per_day: number };
	cloud_run_apps: number;
	publishes: { running: number; succeeded_today: number; failed_today: number; minutes_this_month: number };
	workspace_minutes_this_month: number;
	cleanups: { project_id: string; apps: string[]; attempts: number; retry_at: string | null; created_at: string }[];
	databases_to_delete: { project_id: string; resources: string[]; created_at: string }[];
};

export type DatabaseProject = { id: string; name: string; owner: string | null };

export type AdminSandbox = {
	id: string;
	project_id: string;
	project_name: string;
	provider: string;
	sandbox_id: string;
	state: string;
	phase: SandboxPhase;
	current: boolean;
	created_at: string;
	updated_at: string;
	ended_at: string | null;
};

/** Made ahead for new projects, so in no project yet; `sandbox_id` is null until it exists. */
export type SpareSandbox = {
	id: string;
	provider: string;
	sandbox_id: string | null;
	state: 'making' | 'ready';
	created_at: string;
};

export type AdminIssue = {
	number: number;
	title: string;
	kind: string;
	severity: string;
	status: 'open' | 'closed';
	column_name: string | null;
	created_at: string;
	updated_at: string;
	closed_at: string | null;
};

export type AdminProjectIssues = { project: { id: string; name: string }; issues: AdminIssue[] };

/** A length of time a plan can be paid for, and what it takes off. */
export type BillingTerm = { id: string; months: number; discount_percent: number; label: string; is_active: boolean; sort_order: number };

export type AdminCoupon = {
	id: string;
	code: string;
	description: string | null;
	discount_kind: 'percent' | 'amount';
	discount_value: number;
	max_redemptions: number | null;
	per_user_limit: number;
	starts_at: string | null;
	ends_at: string | null;
	/** Empty: any plan. */
	plan_ids: string[];
	min_months: number;
	first_payment_only: boolean;
	is_active: boolean;
	redemptions: number;
};

export type PaymentStatus = 'pending' | 'paid' | 'expired' | 'failed' | 'cancelled';

export type AdminPayment = {
	id: string;
	plan_name: string;
	term_months: number;
	amount: number;
	currency: string;
	status: PaymentStatus;
	paid_at: string | null;
	payment_method: string | null;
	created_at: string;
	user_email: string | null;
};

export type AdminPaymentPage = { items: AdminPayment[]; total: number; page: number; page_size: number };

export type AdminScaffoldFile = { path: string; content: string };

export type AdminScaffoldSummary = {
	stack: string;
	name: string;
	description: string;
	file_count: number;
	is_custom: boolean;
	updated_at: string | null;
};

export type AdminScaffoldsListResponse = { scaffolds: AdminScaffoldSummary[] };

export type AdminScaffoldTemplate = {
	stack: string;
	name: string;
	description: string;
	files: AdminScaffoldFile[];
	is_custom: boolean;
	updated_at: string | null;
};

export type AnalyticsRange = '7d' | '30d' | '90d';
export type AnalyticsViewport = 'all' | 'desktop' | 'tablet' | 'mobile';
export type AnalyticsSection = 'overview' | 'home' | 'chat';

export type AnalyticsNamedShare = {
	key: string;
	count: number;
	share_pct: number;
};

export type AdminAnalyticsOverview = {
	range: AnalyticsRange;
	viewport: AnalyticsViewport;
	kpis: {
		dau: number;
		wau: number;
		mau: number;
		stickiness_pct: number;
		home_to_prompt_pct: number;
		reply_completion_pct: number;
		positive_feedback_pct: number | null;
		total_prompts: number;
		total_replies: number;
		shares_created: number;
		shared_views: number;
	};
	daily: {
		date: string;
		active_users: number;
		prompts: number;
		replies: number;
		errors: number;
	}[];
	funnel: {
		step: string;
		users: number;
		pct: number;
	}[];
};

export type AdminAnalyticsHome = {
	range: AnalyticsRange;
	viewport: AnalyticsViewport;
	entry_points: AnalyticsNamedShare[];
	composer_modes: AnalyticsNamedShare[];
	top_starters: {
		starter_key: string;
		agent: string;
		clicks: number;
	}[];
	community_actions: AnalyticsNamedShare[];
	palette: {
		opens: number;
		selections: number;
		zero_result_pct: number;
	};
	custom_crew_funnel: {
		opened: number;
		step1_done: number;
		created: number;
		abandoned_pct: number;
	};
	viewport_split: {
		viewport: string;
		visits: number;
		submits: number;
	}[];
};

export type AdminAnalyticsCrewStat = {
	agent_type: string;
	name: string;
	is_custom: boolean;
	turns: number;
	unique_users: number;
	group_turns: number;
	positive_pct: number | null;
	stop_pct: number;
	error_pct: number;
};

export type AdminAnalyticsChat = {
	range: AnalyticsRange;
	viewport: AnalyticsViewport;
	thread_mix: {
		dm_sessions: number;
		group_sessions: number;
		project_sessions: number;
		avg_turns_per_session: number;
	};
	crew_leaderboard: AdminAnalyticsCrewStat[];
	feature_adoption: {
		mentions: number;
		voice_sends: number;
		attachments: number;
		vision_switches: number;
		made_files_ready: number;
		made_files_downloaded: number;
		plans_started: number;
		approvals_approved: number;
		approvals_denied: number;
		regenerates: number;
		model_switches: number;
	};
	feedback_reasons: AnalyticsNamedShare[];
	attachment_issues: {
		diagnostic: string;
		count: number;
		recovered_count: number;
	}[];
	shares: {
		created: number;
		masked_pct: number;
		files_open_pct: number;
		total_views: number;
		open_reports: number;
	};
};

export type JourneyMoment = 'first_word' | 'opened' | 'preview_running' | 'first_page' | 'first_version' | 'first_link';

export type AdminJourneys = {
	projects: number;
	stops: number | null;
	cost_per_first_version_usd: number | null;
	moments: { moment: JourneyMoment; reached: number; seconds: number | null }[];
};

// Observability (admin_logs.rs): what happened, newest first, a page at a time.
export type LogFeed<Entry> = { entries: Entry[]; page: number; more: boolean };

export type LogEntry = SandboxEntry | TurnEntry | BuildEntry | DeploymentEntry;

export type SandboxEntry = {
	id: number;
	project_id: string;
	project_name: string;
	owner_email: string | null;
	provider: string;
	sandbox_id: string | null;
	from_state: string;
	state: string;
	attempts: number;
	error: string | null;
	created_at: string;
};

/** A project in the sandbox log: what its sandbox changed to last, and how much there is to read. */
export type SandboxProject = {
	project_id: string;
	project_name: string;
	owner_email: string | null;
	provider: string;
	state: string;
	changed_at: string;
	entries: number;
	problems: number;
};

export type TurnProblem = { kind: 'no_answer' | 'cut_off' | 'hand_off' | 'retried'; agent: string; model: string | null; detail: string };

export type TurnEntry = {
	id: string;
	lane: string;
	project_id: string | null;
	project_name: string | null;
	person_email: string | null;
	crew: string[];
	status: string;
	attempts: number;
	waited_seconds: number;
	ran_seconds: number | null;
	error: string | null;
	problems: TurnProblem[];
	created_at: string;
};

export type BuildEntry = {
	id: string;
	kind: 'command' | 'publish';
	project_id: string;
	project_name: string;
	owner_email: string | null;
	command: string | null;
	runner: string | null;
	status: string;
	exit_code: number | null;
	seconds: number | null;
	error: string | null;
	output: string | null;
	created_at: string;
};

export type DeploymentEntry = {
	id: string;
	project_id: string;
	project_name: string;
	owner_email: string | null;
	environment: string;
	provider: string;
	status: string;
	url: string | null;
	version: number | null;
	rollback: boolean;
	seconds: number | null;
	phase: string | null;
	step: string | null;
	error: string | null;
	output: string | null;
	created_at: string;
};
