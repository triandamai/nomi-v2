import type { SandboxLogs, SandboxStatus } from '$lib/adapters/api';
import type { PreviewReadyEvent } from '$lib/adapters/build';
import { m } from '$lib/paraglide/messages';
import { isCreating, lastAnswer, sandboxView, type SandboxPhase } from './sandbox';
import { appendOutput, capLog } from './terminal';

// Runs a project in the backend's sandbox while its workspace is open: wakes it, keeps it awake
// with the page's heartbeat, follows its phase and reads its log. The sandbox already has the
// project's files and runs Koda's commands itself. Leaving the page stops the heartbeat; the
// sandbox then idles out on its own. The preview address holds a secret token, so it's kept in
// `previewUrl` for the preview frame and nowhere else.

/** The heartbeat that keeps the sandbox awake. */
const BEAT_MS = 20_000;
/** The backend's phases for a sandbox that isn't running or on its way up: opening the workspace wakes it. */
const AT_REST = ['idle', 'stopped', 'stopping'];
const RESTARTS = 2;
const STAYS_UP_MS = 60_000;
/** How often the page asks while it waits: the event that says it's ready can be missed. */
const ASK_MS = 5_000;
/** Waiting this long with nothing new is no longer "a few seconds": the page says so. */
const SLOW_MS = 120_000;
const WAITING: SandboxPhase[] = ['loading', 'waking', 'starting'];

export class SandboxRuntime {
	phase = $state<SandboxPhase>('loading');
	previewUrl = $state<string | null>(null);
	log = $state('');
	error = $state<string | null>(null);
	starter = $state(false);
	creating = $state(false);
	answered = $state.raw<PreviewReadyEvent | null>(null);

	#base: string;
	#started = false;
	/**
	 * A start was asked for and the backend hasn't moved yet: it still answers with where the
	 * sandbox is (stopped, stopping, not made) until its worker picks the start up.
	 */
	#asked = false;
	/** The crew hasn't finished a first build: the sandbox starts once it has. */
	#awaitingBuild = false;
	#offset = 0;
	#reading = false;
	#timers: ReturnType<typeof setInterval>[] = [];
	#unlisten: (() => void) | null = null;
	#opened = false;
	#restarts = 0;
	#refused = false;
	#upSince: number | null = null;
	#slow = false;
	#movedAt = 0;
	#seen = new Set<string>();
	#asking = false;

	constructor(projectId: string) {
		this.#base = `/projects/${encodeURIComponent(projectId)}/sandbox`;
	}

	async start() {
		if (this.#started) return;
		this.#started = true;
		void this.#beat();
		this.#timers = [setInterval(() => void this.#beat(), BEAT_MS), setInterval(() => void this.#ask(), ASK_MS)];
		this.#waitAfresh();
		document.addEventListener('visibilitychange', this.#lookedAtAgain);
		const status = await this.#refresh();
		// Nothing to preview until the crew's first build, or no answer yet: a later read starts it.
		if (!status || status.preview_ready === false) {
			this.#awaitingBuild = true;
			this.#opened = true;
			return;
		}
		await this.#wake(status);
		this.#opened = true;
		await this.#keepUp();
	}

	/**
	 * Opening the workspace wakes a sandbox that's asleep or not made yet. One that is still
	 * stopping (the workspace was closed a moment ago) starts again once it has stopped.
	 */
	async #wake(status: SandboxStatus) {
		if (AT_REST.includes(status.phase) || status.state === 'none') {
			this.phase = 'waking';
			await this.#command('start');
		}
	}

	/** The sandbox changed on MQTT: re-read status and log. */
	async onSandboxChange() {
		if (!this.#started) return;
		await this.#refresh();
	}

	/** Listens to sandbox changes from the project's live link or an MQTT listener. */
	listen(subscribe: (listener: (phase: string) => void) => () => void): () => void {
		this.#unlisten?.();
		const off = subscribe(() => {
			void this.onSandboxChange();
		});
		this.#unlisten = off;
		return off;
	}

	stop() {
		this.#started = false;
		for (const timer of this.#timers) clearInterval(timer);
		this.#timers = [];
		document.removeEventListener('visibilitychange', this.#lookedAtAgain);
		this.#unlisten?.();
		this.#unlisten = null;
	}

	async retry() {
		if (!this.#started) return;
		this.#restarts = 0;
		this.#refused = false;
		await this.#startAgain(true);
	}

	async ensureAwake() {
		if (!this.#started || this.#asked || this.#awaitingBuild) return;
		if (this.phase === 'stopped') {
			await this.retry();
			return;
		}
		if (this.phase === 'running') {
			void this.#beat();
			await this.#refresh();
		}
	}

	async #startAgain(retry = false) {
		this.#waitAfresh();
		this.error = null;
		this.phase = 'waking';
		await this.#command('start', retry);
	}

	async #keepUp() {
		if (!this.#started || this.#slow || this.#asked || this.#awaitingBuild) return;
		if (this.phase === 'running') {
			this.#upSince ??= Date.now();
			return;
		}
		if (this.#upSince !== null && Date.now() - this.#upSince >= STAYS_UP_MS) this.#restarts = 0;
		if (this.phase !== 'stopped' && this.phase !== 'failed') return;
		this.#upSince = null;
		if (this.#refused || this.#restarts >= RESTARTS || document.hidden) return;
		this.#restarts += 1;
		await this.#startAgain();
	}

	#waitAfresh() {
		this.#slow = false;
		this.#seen.clear();
		this.#movedAt = Date.now();
	}

	async #ask() {
		if (this.#asking || !(this.#slow || WAITING.includes(this.phase))) return;
		// Nobody is waiting in a tab that isn't looked at.
		if (document.hidden) return void (this.#movedAt = Date.now());
		this.#asking = true;
		try {
			await this.#refresh();
			this.#tellSlow();
		} finally {
			this.#asking = false;
		}
	}

	/** Still waiting with nothing new for too long: say so, and keep asking behind it. */
	#tellSlow() {
		if (!this.#started) return;
		if (WAITING.includes(this.phase) && Date.now() - this.#movedAt >= SLOW_MS) this.#slow = true;
		if (!this.#slow || !WAITING.includes(this.phase)) return;
		this.phase = 'failed';
		this.error = m.sandbox_slow_body();
	}

	/** A state it hasn't been in during this wait is progress; going round the same ones isn't. */
	#noteState(state: string) {
		if (this.#seen.has(state)) return;
		this.#seen.add(state);
		this.#movedAt = Date.now();
	}

	#lookedAtAgain = () => {
		if (document.hidden || !this.#started) return;
		if (this.phase === 'stopped' || this.phase === 'failed') {
			void this.#keepUp();
			return;
		}
		void this.#beat();
		void this.#refresh();
	};

	async #command(action: 'start' | 'stop', retry = false) {
		this.#asked = action === 'start';
		const body = action === 'start' && retry ? JSON.stringify({ retry: true }) : undefined;
		const response = await fetch(`${this.#base}/${action}`, { method: 'POST', body }).catch(() => null);
		if (!this.#started) return;
		if (!response?.ok) {
			this.phase = 'failed';
			this.error = response ? (await response.text()).trim() : '';
			this.#asked = false;
			this.#refused = response !== null && response.status < 500;
			return;
		}
		await this.#refresh();
	}

	async #beat() {
		// A missed beat is caught by the next one.
		await fetch(`${this.#base}/beat`).catch(() => null);
	}

	async #refresh(): Promise<SandboxStatus | null> {
		const response = await fetch(`${this.#base}/status`).catch(() => null);
		if (!this.#started || !response?.ok) return null;
		const status = (await response.json()) as SandboxStatus;
		if (!this.#started) return null;
		const view = sandboxView(status);
		// The backend has moved on from where the sandbox rested: what it says from here on is shown as it is.
		if (!AT_REST.includes(status.phase)) this.#asked = false;
		this.#noteState(status.state);
		this.creating = isCreating(status.state, this.creating);
		const phase = this.#asked ? 'waking' : view.phase;
		if (!WAITING.includes(phase)) this.#waitAfresh();
		this.phase = phase;
		this.answered = lastAnswer(status);
		this.starter = status.starter === true;
		this.previewUrl = view.previewUrl;
		this.error = view.error;
		this.#tellSlow();
		if (status.phase === 'waking' || status.phase === 'running' || status.phase === 'error') await this.#readLog();
		if (this.#awaitingBuild && status.preview_ready !== false) {
			this.#awaitingBuild = false;
			await this.#wake(status);
		} else if (this.#opened) await this.#keepUp();
		return status;
	}

	async #readLog() {
		// A poll that lands during a read would read the same offset twice.
		if (this.#reading) return;
		this.#reading = true;
		try {
			const response = await fetch(`${this.#base}/logs?offset=${this.#offset}`).catch(() => null);
			if (!this.#started || !response?.ok) return;
			const logs = (await response.json()) as SandboxLogs;
			if (logs.text) {
				this.log = capLog(appendOutput(this.log, logs.text));
				this.#movedAt = Date.now();
			}
			this.#offset = logs.next_offset;
		} finally {
			this.#reading = false;
		}
	}
}
