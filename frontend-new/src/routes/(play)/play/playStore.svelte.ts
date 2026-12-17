import { deserialize } from '$app/forms';
import { goto, invalidate } from '$app/navigation';
import type { RenderedMessage } from '$lib/adapters/api';
import { connectChat, type ChatEvent } from '$lib/chat/events';
import { applyChatEvent, idleTurn, isWorking, type LiveTurn } from '$lib/chat/turn';
import { CREW, type CrewId } from '$lib/ds/agents/crew';
import { m } from '$lib/paraglide/messages';
import { launchDateLabel } from '$lib/waitlist/launch';
import { NomiRedesignStore, type ActivityItem, type AppProject, type ChatMessage, type DemoNotice, type ThemeMode } from '../../redesign/store.svelte';

export type PlayBuild = {
	id: string;
	name: string;
	sessionId: string;
	filesVersion: number;
	messages: RenderedMessage[];
	usedUp: boolean;
	usage: { used: number; allowance: number } | null;
	preview: string | null;
	live: string | null;
	canPublish: boolean;
	publishing: boolean;
	publishError: string | null;
};

export type PlayData = {
	status: { open: boolean; full: boolean; usedTokens: number; budgetTokens: number; model: string | null; keepDays: number } | null;
	launchDate: string;
	build: PlayBuild | null;
};

type Problem = 'empty' | 'offline' | 'off' | 'full' | 'rate_limited' | 'failed' | 'send_failed' | 'publish_failed';

const REFRESH: ChatEvent['kind'][] = ['TurnCompleted', 'TurnFailed', 'MessageCreated', 'MessageUpdated', 'MessagesDeleted', 'ChatSettled'];

const crewOf = (name: string | null | undefined): CrewId => CREW.find((member) => member.name === name)?.id ?? 'nomi';

const tokens = new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 1 });

const amount = (used: number, total: number) => ({
	left: tokens.format(Math.max(0, total - used)),
	total: tokens.format(total),
	share: total > 0 ? Math.min(1, used / total) : 1,
});

const clock = (at: string) => new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).format(new Date(at));

const host = (url: string) => url.replace(/^https?:\/\//, '').replace(/\/$/, '');

function chatOf(messages: RenderedMessage[]): ChatMessage[] {
	return messages.map((message) =>
		message.sender === 'user'
			? { id: message.id, sender: 'user', time: clock(message.created_at), text: message.content }
			: {
					id: message.id,
					sender: 'assistant',
					agent: crewOf(message.agent_display_name),
					time: clock(message.created_at),
					text: message.content,
					html: message.content_html,
					activities: message.steps?.map((step) => ({ tool: step.tool, target: step.detail ?? undefined, kind: 'edit' as const })),
				},
	);
}

function projectOf(build: PlayBuild): AppProject {
	return {
		id: build.id,
		name: build.name,
		kind: 'web',
		workspace: 'Demo',
		status: build.live ? 'live' : 'building',
		agent: 'koda',
		url: build.live ? host(build.live) : 'preview',
		version: `v${build.filesVersion}`,
		unpublishedChanges: build.live || !build.preview ? 0 : 1,
		updated: 'Just now',
		summary: '',
		milestones: [],
		nextSteps: [],
		chat: chatOf(build.messages),
		files: [],
		tables: [],
		issues: [],
		consoleLines: [],
		traffic: [],
		secrets: [],
		members: [],
		previewSrc: build.preview,
		liveUrl: build.live,
	};
}

export class PlayStore extends NomiRedesignStore {
	data = $state<PlayData>({ status: null, launchDate: '', build: null });
	problem = $state<Problem | null>(null);
	publishFailure = $state<string | null>(null);
	feedLost = $state(false);
	turn = $state<LiveTurn>(idleTurn());
	steps = $state<ActivityItem[]>([]);
	pending = false;
	poll: ReturnType<typeof setTimeout> | undefined;

	constructor(data: PlayData, theme: ThemeMode) {
		super();
		this.theme = theme;
		this.railOpen = false;
		this.chats = [];
		this.inbox = [];
		this.workspaces = [{ name: 'Demo', meta: 'No sign-up' }];
		this.activeWorkspace = 'Demo';
		this.sync(data);
	}

	get currentModelLabel(): string {
		return this.data.status?.model ?? 'DeepSeek';
	}

	sync(data: PlayData) {
		const wasPublishing = this.data.build?.publishing ?? false;
		this.data = data;
		const build = data.build;
		if (wasPublishing && build && !build.publishing && build.live && !build.publishError) this.toast('Published', host(build.live));
		this.apps = build ? [projectOf(build)] : [];
		if (build) {
			this.activeAppId = build.id;
			this.mode = 'app';
			this.activeAppTool = 'preview';
		} else {
			this.mode = 'agent';
			this.agentPage = 'home';
		}
		this.settle();
		clearTimeout(this.poll);
		if (build?.publishing) this.poll = setTimeout(() => invalidate('play:page'), 3000);
	}

	settle() {
		const build = this.data.build;
		const awaiting = Boolean(build && !build.usedUp && build.messages.at(-1)?.sender === 'user');
		this.streaming = this.pending || isWorking(this.turn) || awaiting;
		this.streamingAgent = this.turn.agent ? crewOf(this.turn.agent) : 'koda';
		this.liveSteps = this.steps.length ? this.steps : [{ tool: 'Working', target: build?.name, kind: 'think' }];
		this.demo = this.demoState();
	}

	demoState() {
		const { status, build, launchDate } = this.data;
		const launch = launchDate ? launchDateLabel(launchDate, 'en') : '';
		const notice = this.notice(launch);
		return {
			budget: amount(status?.usedTokens ?? 0, status?.budgetTokens ?? 0),
			allowance: build?.usage ? amount(build.usage.used, build.usage.allowance) : null,
			keepDays: status?.keepDays ?? 7,
			starters: [
				{ label: m.play_starter_kasir(), prompt: m.play_starter_kasir_prompt(), agent: 'koda' as CrewId },
				{ label: m.play_starter_stok(), prompt: m.play_starter_stok_prompt(), agent: 'dana' as CrewId },
				{ label: m.play_starter_servis(), prompt: m.play_starter_servis_prompt(), agent: 'kala' as CrewId },
			],
			notice,
			locked: build ? build.usedUp : status === null || !status.open || status.full || this.problem === 'full' || this.problem === 'off',
			waitlist: '/waitlist#join',
		};
	}

	notice(launch: string): DemoNotice | null {
		const { status, build } = this.data;
		const total = tokens.format(status?.budgetTokens ?? 0);
		if (build?.usedUp) return { tone: 'cost', title: 'Your demo tokens are used up', detail: `Your project is still here to open and publish. Join the waitlist and we'll tell you when Nomi launches on ${launch}.` };
		if (!build && status === null) return { tone: 'error', title: "The demo can't open right now", detail: "We can't reach the demo server. Try again in a moment." };
		if (!build && (status?.open === false || this.problem === 'off')) return { tone: 'offline', title: 'The demo is closed for now', detail: "We're getting it ready again. Meanwhile, join the waitlist or read our manifesto." };
		if (!build && (status?.full || this.problem === 'full')) return { tone: 'cost', title: "The demo's tokens are used up", detail: `All ${total} demo tokens went into building apps. Join the waitlist and we'll tell you when Nomi launches on ${launch}.` };
		if (this.feedLost) return { tone: 'offline', title: 'The live connection dropped', detail: 'Reload the page to keep following the crew.' };
		if (this.problem === 'offline') return { tone: 'offline', title: "You're offline", detail: 'Reconnect, then send it again.' };
		if (this.problem === 'rate_limited') return { tone: 'error', title: 'Too many demos from this network today', detail: 'Try again tomorrow, or join the waitlist.' };
		if (this.problem === 'failed') return { tone: 'error', title: "The demo didn't start", detail: 'Send it again.' };
		if (this.problem === 'send_failed') return { tone: 'error', title: "Your message didn't send", detail: 'Send it again.' };
		const failure = this.publishFailure ?? build?.publishError ?? null;
		if (failure !== null && !build?.publishing) return { tone: 'error', title: 'Publishing failed', detail: failure ? `${failure}. Try again.` : 'Try again.' };
		return null;
	}

	follow(sessionId: string) {
		let refresh: ReturnType<typeof setTimeout> | undefined;
		const reload = () => {
			clearTimeout(refresh);
			refresh = setTimeout(() => invalidate('play:page'), 250);
		};
		const close = connectChat({
			sessionId,
			handlers: {
				opened: () => {
					this.feedLost = false;
					reload();
				},
				event: (event) => {
					this.turn = applyChatEvent(this.turn, event, Date.now());
					if (event.kind === 'AgentPhaseChanged' && event.phase === 'calling_tool' && event.detail) {
						this.steps = [...this.steps, { tool: event.detail, target: event.subject ?? undefined, kind: 'edit' }];
					}
					if (!isWorking(this.turn)) this.steps = [];
					this.settle();
					if (REFRESH.includes(event.kind)) reload();
				},
				lost: () => {
					this.feedLost = true;
					this.settle();
				},
			},
		});
		return () => {
			close();
			clearTimeout(refresh);
		};
	}

	async run(action: 'start' | 'send' | 'publish', prompt?: string) {
		if (!navigator.onLine) {
			this.problem = 'offline';
			this.settle();
			return;
		}
		const body = new FormData();
		if (prompt !== undefined) body.set('prompt', prompt);
		this.problem = null;
		this.publishFailure = null;
		this.pending = action !== 'publish';
		this.settle();
		const response = await fetch(`/play?/${action}`, { method: 'POST', body, headers: { 'x-sveltekit-action': 'true' } }).catch(() => null);
		const result = response ? deserialize(await response.text()) : null;
		this.pending = false;
		if (result?.type === 'redirect') {
			await goto(result.location, { invalidateAll: true });
			return;
		}
		if (result?.type === 'failure') {
			const problem = (result.data?.problem as Problem | undefined) ?? 'failed';
			if (problem === 'publish_failed') this.publishFailure = String(result.data?.message ?? '');
			else this.problem = problem;
		} else if (!result || result.type === 'error') {
			this.problem = response ? 'failed' : 'offline';
		}
		await invalidate('play:page');
		this.settle();
	}

	openHome() {
		if (this.apps.length) this.openApp(this.apps[0].id);
		else super.openHome();
	}

	startNewApp(_name: string, _kind: unknown, prompt: string) {
		void this.run('start', prompt.trim());
	}

	startNewChat(text: string) {
		void this.run('start', text.trim());
	}

	sendBuildPrompt(text: string) {
		const clean = text.trim();
		if (!clean) return;
		const app = this.activeApp;
		app.chat = [...app.chat, { id: `sent-${Date.now()}`, sender: 'user', time: clock(new Date().toISOString()), text: clean }];
		void this.run('send', clean);
	}

	publishActiveApp() {
		this.publishOpen = false;
		this.toast('Publishing…', this.activeApp.name, 'info');
		void this.run('publish');
	}

	copyLiveLink() {
		const live = this.activeApp?.liveUrl;
		if (!live) return;
		void navigator.clipboard.writeText(live).then(() => this.toast('Live link copied', host(live), 'info'));
	}

	openLiveLink() {
		const target = this.activeApp?.liveUrl ?? this.activeApp?.previewSrc;
		if (target) window.open(target, '_blank', 'noopener');
	}
}
