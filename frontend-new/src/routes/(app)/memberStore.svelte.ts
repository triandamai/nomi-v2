import { deserialize } from '$app/forms';
import { goto, invalidate } from '$app/navigation';
import { page } from '$app/state';
import type { ModelOptions, ProjectKind, ProjectSummary, ShowcaseApp, ThinkingLevel as ApiThinkingLevel } from '$lib/adapters/api';
import type { BuildMode } from '$lib/adapters/build';
import type { SidebarThread, WorkspaceRow } from '$lib/adapters/shell';
import type { CrewId } from '$lib/ds/agents/crew';
import type { AgentShapeName, AgentTone } from '$lib/agentShapes';
import { blockedReason, composeMessage, extensionOf, formatBytes, kindLabel, progressParts } from '$lib/chat/attachments';
import { formatGroupName, mentionedAgents, rememberGroupChat } from '$lib/chat/dmThreads';
import { startChat } from '$lib/chat/start';
import { ComposerUploads, type Chip } from '$lib/chat/uploads.svelte';
import { m } from '$lib/paraglide/messages';
import { opening } from '$lib/projects/opening.svelte';
import { getLocale } from '$lib/paraglide/runtime';
import { searchGroups, type SearchGroup, type SearchHit } from '$lib/search';
import { applyTheme } from '$lib/theme';
import type { ModelOption, ThinkingLevel } from '$lib/ui/blocks/ModelPicker.svelte';

export type ThemeMode = 'dark' | 'light';

export type HomeAppSummary = {
	id: string;
	name: string;
	kind: ProjectKind;
	status: 'live' | 'draft' | 'building';
	agent: CrewId;
	url: string;
	updated: string;
};

export type HomeCrewMember = {
	id: CrewId;
	name: string;
	role: string;
	shape?: AgentShapeName;
	tone?: AgentTone;
	isOwn?: boolean;
	status: 'working' | 'idle';
};

export type PlanCardData = {
	title: string;
	share: number;
	usage: string;
	reset: string;
};

export type MemberData = {
	person: { name: string; firstName: string };
	usage: { plan: string; used: number; share: string; resets: string } | null;
	theme: ThemeMode;
	unread: number;
	workspaces: WorkspaceRow[];
	projectsWorkspace: { id: string; name: string } | null;
	threads: SidebarThread[];
	projects: ProjectSummary[];
	plans?: boolean;
	models: ModelOptions;
	showcase: { items: ShowcaseApp[]; failed: boolean };
	crew: { agent?: CrewId; look?: CrewId; shape?: AgentShapeName; tone?: AgentTone; agentType?: string; isOwn?: boolean; name: string; role: string; state?: string }[];
	chat: { enterSends: boolean; startsWith: CrewId | null };
	streamLoading: boolean;
};

export type SubmitOutcome =
	| { ok: true }
	| { ok: false; kind: 'offline' | 'error'; title: string; detail?: string };

const REASONS = {
	connection_lost: m.files_reason_connection_lost,
	server_error: m.files_reason_server_error,
	storage_full: m.files_reason_storage_full,
	too_large: m.files_reason_too_large,
	rejected: m.files_reason_server_error,
};

const initials = (name: string) =>
	name
		.split(/\s+/)
		.filter(Boolean)
		.slice(0, 2)
		.map((part) => part.charAt(0).toUpperCase())
		.join('');

const hostOf = (url: string) => url.replace(/^https?:\/\//, '').replace(/\/$/, '');

function uniqueBy<T, K>(items: T[], keyOf: (item: T) => K): T[] {
	const seen = new Set<K>();
	const out: T[] = [];
	for (const item of items) {
		const key = keyOf(item);
		if (seen.has(key)) continue;
		seen.add(key);
		out.push(item);
	}
	return out;
}

function modelsOf(options: ModelOptions): ModelOption[] {
	return uniqueBy(
		options.groups.flatMap((group) =>
			group.models
				.filter((model) => model.enabled)
				.map((model) => ({
					id: model.key,
					label: model.label,
					provider: group.source === 'nomi' ? m.models_nomi_credits() : group.label,
					badge: '',
					note: '',
					group: group.source === 'nomi' ? ('nomi' as const) : ('byok' as const),
				})),
		),
		(model) => `${model.group}:${model.id}`,
	);
}

function appOf(project: ProjectSummary): HomeAppSummary {
	const day = new Intl.DateTimeFormat(getLocale(), { day: 'numeric', month: 'short' });
	return {
		id: project.id,
		name: project.name,
		kind: project.kind ?? 'web',
		status: project.deploy_url ? 'live' : project.status === 'ready' ? 'draft' : 'building',
		agent: 'koda',
		url: project.deploy_url ? hostOf(project.deploy_url) : '',
		updated: day.format(new Date(project.updated_at)),
	};
}

export class MemberStore {
	data = $state<MemberData | null>(null);
	theme = $state<ThemeMode>('dark');
	railOpen = $state(true);
	searchOpen = $state(false);
	streaming = $state(false);
	streamLoading = $state(true);
	composerFocus = $state(0);

	person = $state({ name: '', firstName: '', initials: '', plan: '' });
	planCard = $state<PlanCardData | null>(null);
	unreadCount = $state(0);
	workspaces = $state<WorkspaceRow[]>([]);
	activeWorkspaceId = $state<string | null>(null);
	activeWorkspace = $state('');
	switchingWorkspace = $state(false);
	workspaceError = $state<string | null>(null);

	threads = $state<SidebarThread[]>([]);
	apps = $state<HomeAppSummary[]>([]);
	crew = $state<HomeCrewMember[]>([]);
	showcase = $state<ShowcaseApp[]>([]);
	showcaseFailed = $state(false);
	remixingId = $state<string | null>(null);
	remixError = $state<string | null>(null);

	enterSends = $state(true);
	startsWith = $state<CrewId | null>(null);
	models = $state<ModelOption[]>([]);
	selectedModel = $state('');
	selectedThinking = $state<ThinkingLevel>('Medium');

	uploads: ComposerUploads;
	uploadNote = $state('');
	plans = $state(false);
	submitError = $state<{ kind: 'offline' | 'error'; title: string; detail?: string } | null>(null);

	searching = $state(false);
	searchFailed = $state(false);
	found = $state<SearchGroup[] | null>(null);
	#searchTimer: ReturnType<typeof setTimeout> | undefined;
	#searchingFor = '';

	constructor(data: MemberData) {
		this.uploads = new ComposerUploads({
			announce: ({ kind, name }) =>
				(this.uploadNote =
					kind === 'uploaded'
						? m.files_live_uploaded({ name })
						: kind === 'failed'
							? m.files_live_failed({ name })
							: m.files_live_rejected({ name })),
			discard: (id) => void fetch(`/attachments/${id}`, { method: 'DELETE', keepalive: true }).catch(() => undefined),
		});
		this.selectedModel = data.models.current?.key ?? '';
		this.sync(data);
	}

	sync(data: MemberData) {
		this.data = data;
		this.plans = data.plans ?? false;
		this.theme = data.theme;
		this.streamLoading = data.streamLoading;
		this.person = {
			name: data.person.name,
			firstName: data.person.firstName,
			initials: initials(data.person.name),
			plan: data.usage?.plan ?? '',
		};
		this.planCard = data.usage
			? { title: data.usage.plan, share: data.usage.used, usage: data.usage.share, reset: data.usage.resets }
			: null;
		this.unreadCount = data.unread;
		this.workspaces = uniqueBy(data.workspaces, (ws) => ws.id);
		this.activeWorkspaceId = data.projectsWorkspace?.id ?? this.workspaces[0]?.id ?? null;
		this.activeWorkspace = data.projectsWorkspace?.name ?? this.workspaces[0]?.name ?? '';
		this.threads = uniqueBy(data.threads, (thread) => thread.id);
		this.apps = uniqueBy(data.projects.map(appOf), (app) => app.id);
		this.showcase = uniqueBy(data.showcase.items, (item) => item.id);
		this.showcaseFailed = data.showcase.failed;
		this.crew = data.crew.flatMap((member) => {
			const id = member.agent ?? member.look;
			if (!id) return [];
			return [
				{
					id,
					name: member.name,
					role: member.role,
					shape: member.shape,
					tone: member.tone,
					isOwn: member.isOwn,
					status: member.state ? ('working' as const) : ('idle' as const),
				},
			];
		});
		this.enterSends = data.chat.enterSends;
		this.startsWith = data.chat.startsWith;
		this.models = modelsOf(data.models);
		if (!this.models.some((model) => model.id === this.selectedModel)) {
			const preferred = data.models.current?.key;
			this.selectedModel = (preferred && this.models.some((model) => model.id === preferred) ? preferred : this.models[0]?.id) ?? '';
		}
	}

	get workingThreadsCount(): number {
		return this.threads.filter((thread) => thread.working).length;
	}

	get uploadsBlocked(): boolean {
		return blockedReason(this.uploads.chips) !== null;
	}

	get uploadHint(): string {
		const blocked = blockedReason(this.uploads.chips);
		if (blocked?.kind === 'rejected') return m.files_hint_rejected({ name: blocked.name });
		if (blocked?.kind === 'failed') return blocked.count === 1 ? m.files_hint_failed_one() : m.files_hint_failed_many({ count: String(blocked.count) });
		return '';
	}

	fileDetail(chip: Chip): string {
		if (chip.status === 'uploading') {
			const progress = m.files_progress(progressParts(chip.progress ?? 0, chip.size));
			return chip.again ? m.files_again({ progress }) : progress;
		}
		if (chip.status === 'failed') return m.files_upload_failed({ reason: REASONS[chip.failure ?? 'server_error']() });
		if (chip.status === 'rejected') return extensionOf(chip.name) ? m.files_rejected({ ext: extensionOf(chip.name) }) : m.files_rejected_plain();
		return `${kindLabel({ name: chip.name, kind: chip.uploaded?.kind ?? '' })} · ${formatBytes(chip.size)}`;
	}

	#withFiles(text: string): string {
		return composeMessage(
			text,
			this.uploads.uploaded.map((file) => file.reference),
		);
	}

	focusComposer() {
		this.composerFocus += 1;
	}

	lookUp(query: string) {
		clearTimeout(this.#searchTimer);
		const wanted = query.trim();
		this.#searchingFor = wanted;
		this.found = null;
		this.searchFailed = false;
		this.searching = Boolean(wanted);
		if (!wanted) return;
		this.#searchTimer = setTimeout(async () => {
			const response = await fetch(`/search?q=${encodeURIComponent(wanted)}`).catch(() => null);
			const answer = response?.ok ? ((await response.json().catch(() => null)) as { results: SearchHit[] } | null) : null;
			if (this.#searchingFor !== wanted) return;
			this.searching = false;
			if (!answer) return void (this.searchFailed = true);
			this.found = searchGroups(answer.results, new Date());
		}, 250);
	}

	searchLabel(kind: SearchGroup['kind']): string {
		return kind === 'chat' ? m.search_group_chat() : kind === 'memory' ? m.search_group_memory() : m.search_group_file();
	}

	openFound(href: string) {
		this.#searchingFor = '';
		this.searchOpen = false;
		this.found = null;
		void goto(href);
	}

	openHome() {
		if (page.url.pathname !== '/') void goto('/');
		else this.focusComposer();
	}

	openCrewList() {
		void goto('/chats');
	}

	openChat(href: string) {
		void goto(href.startsWith('/') ? href : '/chats');
	}

	openAppsList() {
		void goto('/projects');
	}

	openFirstApp() {
		const first = this.apps[0];
		void goto(first ? `/projects/${first.id}` : '/projects');
	}

	openApp(id: string) {
		void goto(this.apps.some((app) => app.id === id) ? `/projects/${id}` : '/projects');
	}

	openInbox() {
		void goto('/inbox');
	}

	openSettings(subpath = '') {
		void goto(subpath ? `/settings/${subpath}` : '/settings');
	}

	toggleTheme() {
		const next: ThemeMode = this.theme === 'dark' ? 'light' : 'dark';
		this.theme = next;
		applyTheme(next);
		void fetch('/preferences', {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ theme: next }),
		}).catch(() => undefined);
	}

	async switchWorkspace(id: string): Promise<boolean> {
		if (this.switchingWorkspace || id === this.activeWorkspaceId) return true;
		const row = this.workspaces.find((ws) => ws.id === id);
		if (!row) return false;
		this.switchingWorkspace = true;
		this.workspaceError = null;
		const response = await fetch('/preferences/project-org', {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ org_id: row.id }),
		}).catch(() => null);
		if (!response?.ok) {
			this.switchingWorkspace = false;
			this.workspaceError = m.home_workspace_switch_failed();
			return false;
		}
		this.activeWorkspaceId = row.id;
		this.activeWorkspace = row.name;
		await Promise.all([invalidate('app:shell'), invalidate('app:projects')]);
		this.switchingWorkspace = false;
		return true;
	}

	async retryHomeData() {
		this.showcaseFailed = false;
		this.remixError = null;
		this.streamLoading = true;
		await invalidate('app:projects');
	}

	async startNewChat(text: string): Promise<boolean> {
		if (this.streaming) return false;
		this.streaming = true;
		this.submitError = null;
		const crewLookup = (this.data?.crew ?? []).flatMap((member) => {
			const mascot = member.agent ?? member.look;
			return mascot ? [{ agent: mascot, name: member.name }] : [];
		});
		const mentioned = mentionedAgents(text, crewLookup);
		const started = await startChat(this.#withFiles(text), {
			model: this.selectedModel || null,
			thinking: this.selectedThinking.toLowerCase() as ApiThinkingLevel,
		});
		this.streaming = false;
		if (started.kind === 'opened') {
			this.uploads.clear();
			const sessionId = started.href.startsWith('/chat/') ? started.href.slice('/chat/'.length) : '';
			if (sessionId && mentioned.length >= 2) {
				rememberGroupChat(
					sessionId,
					mentioned.map((a) => a.agent),
					formatGroupName(mentioned.map((a) => a.name)),
					mentioned.map((a) => a.name),
					true,
				);
			}
			await goto(started.href);
			return true;
		}
		this.submitError =
			started.kind === 'offline'
				? { kind: 'offline', title: m.home_start_failed(), detail: m.home_start_offline() }
				: { kind: 'error', title: m.home_start_failed(), detail: m.projects_start_failed() };
		return false;
	}

	async startNewApp(kind: ProjectKind, prompt: string, mode: BuildMode = 'build'): Promise<boolean> {
		if (this.streaming) return false;
		const body = new FormData();
		if (mode === 'plan') body.set('mode', mode);
		body.set('description', this.#withFiles(prompt));
		body.set('kind', kind);
		if (this.activeWorkspaceId) body.set('org', this.activeWorkspaceId);
		this.streaming = true;
		this.submitError = null;
		if (kind === 'web') {
			opening.draft = '';
			opening.text = prompt;
		}
		let ok = false;
		try {
			ok = await this.#openStarted(body);
			return ok;
		} finally {
			opening.text = null;
			if (!ok) opening.draft = '';
		}
	}

	async #openStarted(body: FormData): Promise<boolean> {
		const response = await fetch('/projects?/start', {
			method: 'POST',
			body,
			headers: { 'x-sveltekit-action': 'true' },
		}).catch(() => null);
		this.streaming = false;
		if (!response) {
			this.submitError = { kind: 'offline', title: m.projects_start_failed(), detail: m.home_start_offline() };
			return false;
		}
		const result = await response
			.text()
			.then((text) => deserialize(text))
			.catch(() => null);
		if (result?.type === 'redirect') {
			this.uploads.clear();
			await goto(result.location);
			return true;
		}
		this.submitError = { kind: 'error', title: m.projects_start_failed() };
		return false;
	}

	async remixShowcase(id: string): Promise<boolean> {
		if (this.remixingId) return false;
		const body = new FormData();
		body.set('id', id);
		if (this.activeWorkspaceId) body.set('org', this.activeWorkspaceId);
		this.remixingId = id;
		this.remixError = null;
		const response = await fetch('/?/remix', {
			method: 'POST',
			body,
			headers: { 'x-sveltekit-action': 'true' },
		}).catch(() => null);
		this.remixingId = null;
		if (!response) {
			this.remixError = m.home_remix_failed_detail();
			return false;
		}
		const result = deserialize(await response.text());
		if (result.type === 'redirect') {
			await goto(result.location);
			return true;
		}
		this.remixError = m.home_remix_failed_detail();
		return false;
	}
}
