import type { PreviewReadyEvent } from '$lib/adapters/build';
import { pageAddress } from './previewFrame';

export type Frame = { key: string; base: string; url: string; version: number | null };

const SETTLE_MS = 250;
const SILENT_MS = 1500;

export class PreviewFrames {
	front = $state.raw<Frame | null>(null);
	back = $state.raw<Frame | null>(null);
	shown = $derived([this.front, this.back].filter((one) => one !== null));

	#page: () => string;
	#base: string | null = null;
	#newest: number | null = null;
	#waiting = false;
	#restarting = false;
	#speaks = false;
	#count = 0;
	#settle: ReturnType<typeof setTimeout> | undefined;
	#silence: ReturnType<typeof setTimeout> | undefined;

	constructor(page: () => string) {
		this.#page = page;
	}

	serve(base: string, version: number | null) {
		if (base === this.#base) {
			if (this.#restarting) this.reload();
			this.#restarting = false;
			return;
		}
		this.#restarting = false;
		this.#base = base;
		this.#newest = version;
		if (this.front) return this.#load();
		this.front = this.#frame('/');
	}

	/** The app is being started again: what is on screen may be from before it stopped answering. */
	restarting() {
		this.#restarting = this.#base !== null;
	}

	answered = ({ version, ok }: PreviewReadyEvent) => {
		if (!ok || this.#base === null || (this.#newest !== null && version <= this.#newest)) return;
		this.#newest = version;
		clearTimeout(this.#settle);
		this.#settle = setTimeout(() => (this.back ? (this.#waiting = true) : this.#load()), SETTLE_MS);
	};

	ready(key: string) {
		if (key === this.front?.key) this.#speaks = true;
		if (key === this.back?.key) this.#show();
	}

	loaded(key: string) {
		if (key !== this.back?.key) return;
		if (!this.#speaks) return this.#show();
		this.#silence = setTimeout(() => (this.back?.base === this.front?.base ? this.#then() : this.#show()), SILENT_MS);
	}

	open(path: string) {
		if (this.#base === null) return;
		clearTimeout(this.#silence);
		this.back = this.#frame(path);
	}

	reload() {
		if (this.#base !== null && !this.back) this.#load();
	}

	clear() {
		clearTimeout(this.#settle);
		clearTimeout(this.#silence);
		this.front = null;
		this.back = null;
		this.#base = null;
		this.#newest = null;
		this.#waiting = false;
		this.#restarting = false;
	}

	#frame(path: string): Frame {
		const base = this.#base!;
		return { key: `preview-${(this.#count += 1)}`, base, url: pageAddress(base, path), version: this.#newest };
	}

	#load() {
		this.back = this.#frame(this.#page());
	}

	#show() {
		clearTimeout(this.#silence);
		this.front = this.back;
		this.#then();
	}

	#then() {
		this.back = null;
		if (!this.#waiting) return;
		this.#waiting = false;
		this.#load();
	}
}
