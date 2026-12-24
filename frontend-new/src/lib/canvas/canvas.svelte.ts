import { isReady, readKey, readPicked, type Picked } from './bridge';
import { CANVAS_MODES, toolFor, type CanvasMode, type CanvasTool, type Pointing } from './modes';
import { aboutPart, kindWords, partName } from './words';

const ANSWER_TIMEOUT_MS = 4000;

export type AboutPart = { id: string; label: string; text: string };

export class Canvas {
	mode = $state<CanvasMode>('browse');
	pointing = $state<Pointing>('waiting');
	picks = $state.raw<Picked[]>([]);
	readonly about = $derived<AboutPart[]>(this.picks.map((picked) => ({ id: picked.key, label: partName(picked), text: aboutPart(picked) })));

	#send: (message: Record<string, unknown>) => void;
	#tools: () => readonly CanvasTool[];
	#giveUp: ReturnType<typeof setTimeout> | undefined;

	constructor(send: (message: Record<string, unknown>) => void, tools: () => readonly CanvasTool[] = () => CANVAS_MODES) {
		this.#send = send;
		this.#tools = tools;
	}

	loading = () => {
		clearTimeout(this.#giveUp);
		this.pointing = 'waiting';
	};

	loaded = () => {
		clearTimeout(this.#giveUp);
		if (this.pointing === 'waiting') this.#giveUp = setTimeout(() => (this.pointing = 'none'), ANSWER_TIMEOUT_MS);
	};

	use = (mode: CanvasMode) => {
		if (mode !== 'browse' && !this.#tools().includes(mode)) return;
		if (this.pointing === 'none' && (mode === 'edit' || mode === 'select')) return;
		this.mode = mode;
		this.#sayMode();
	};

	unpick = (key: string) => {
		this.picks = this.picks.filter((picked) => picked.key !== key);
		if (this.mode === 'select') this.#send({ type: 'nomi:canvas-keep', keys: this.picks.map((picked) => picked.key) });
	};

	sent = () => {
		this.picks = [];
		if (this.mode === 'select') this.use('browse');
	};

	hear = (raw: unknown): boolean => {
		if (isReady(raw)) {
			clearTimeout(this.#giveUp);
			this.pointing = 'ready';
			this.#sayMode();
			return true;
		}
		const picked = readPicked(raw);
		if (picked) {
			if (!this.picks.some((one) => one.key === picked.key)) this.picks = [...this.picks, picked];
			return true;
		}
		const pressed = readKey(raw);
		if (pressed) {
			const next = pressed.command ? null : toolFor({ key: pressed.key });
			if (next) this.use(next);
			return true;
		}
		return false;
	};

	#sayMode() {
		this.#send({ type: 'nomi:toolbar-mode', mode: this.mode, words: kindWords() });
	}
}
