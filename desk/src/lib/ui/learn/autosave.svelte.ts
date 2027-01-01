import type { LearnPage } from '$lib/domain/learn';

export type LearnChange = Partial<Pick<LearnPage, 'title' | 'icon' | 'body'>>;
export type SaveStatus = 'idle' | 'saving' | 'saved' | 'error' | 'conflict' | 'gone';

const PAUSE_MS = 700;
const KEEPALIVE_LIMIT = 20_000;

export class LearnAutosave {
	status = $state<SaveStatus>('idle');
	message = $state('');
	#id: number;
	#version: number;
	#waiting: LearnChange = {};
	#timer: ReturnType<typeof setTimeout> | undefined;
	#running: Promise<void> | null = null;
	#onSaved: (page: LearnPage, change: LearnChange) => void;

	constructor(page: Pick<LearnPage, 'id' | 'version'>, onSaved: (page: LearnPage, change: LearnChange) => void) {
		this.#id = page.id;
		this.#version = page.version;
		this.#onSaved = onSaved;
	}

	get unsaved() {
		return Object.keys(this.#waiting).length > 0;
	}

	get stopped() {
		return this.status === 'conflict' || this.status === 'gone';
	}

	queue(change: LearnChange) {
		Object.assign(this.#waiting, change);
		if (this.stopped) return;
		this.status = 'saving';
		clearTimeout(this.#timer);
		this.#timer = setTimeout(() => void this.flush(), PAUSE_MS);
	}

	discard() {
		clearTimeout(this.#timer);
		this.#waiting = {};
	}

	async flush(): Promise<void> {
		clearTimeout(this.#timer);
		if (this.#running) await this.#running;
		if (!this.unsaved || this.stopped) return;
		this.#running = this.#send();
		await this.#running;
		this.#running = null;
	}

	async #send() {
		const change = this.#waiting;
		this.#waiting = {};
		this.status = 'saving';
		const body = JSON.stringify({ ...change, baseVersion: this.#version });
		try {
			const res = await fetch(`/api/learn/${this.#id}`, {
				method: 'PATCH',
				headers: { 'content-type': 'application/json' },
				body,
				keepalive: body.length < KEEPALIVE_LIMIT,
			});
			const result = await res.json().catch(() => ({}));
			if (res.ok) {
				this.#version = result.version;
				this.status = this.unsaved ? 'saving' : 'saved';
				this.#onSaved(result, change);
				return;
			}
			this.#keep(change);
			if (res.status === 409) this.status = 'conflict';
			else if (res.status === 404) this.status = 'gone';
			else this.#fail(result.errors?.body ?? result.message ?? 'Couldn’t save.');
		} catch {
			this.#keep(change);
			this.#fail('You seem to be offline.');
		}
	}

	#keep(change: LearnChange) {
		this.#waiting = { ...change, ...this.#waiting };
	}

	#fail(message: string) {
		this.status = 'error';
		this.message = message;
	}
}
