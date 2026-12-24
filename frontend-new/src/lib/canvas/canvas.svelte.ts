import { isReady, readKey, readPicked, type Picked, type Spot } from './bridge';
import { Editing, type EditingApi } from './editing.svelte';
import { CANVAS_MODES, toolFor, type CanvasMode, type CanvasTool, type Pointing } from './modes';
import { aboutPart, kindWords, partName } from './words';

const ANSWER_TIMEOUT_MS = 4000;

export type AboutPart = { id: string; label: string; text: string };

export type SharedPart = { tag: string; nth: number; selector: string; at?: Spot | { page: string; nodes: number[] } };
export type PeerOnPart = { id: string; name: string; tone: string } & SharedPart;

function shared({ tag, nth, selector, at }: Picked): SharedPart {
	const place = !at ? null : 'nodes' in at ? at : 'line' in at ? { path: at.path, line: at.line, column: at.column } : null;
	return { tag, nth, selector, ...(place && { at: place }) };
}

const NOTHING_TO_EDIT: EditingApi = {
	look: async () => null,
	theme: async () => null,
	save: async () => ({ failed: 0 }),
	addPicture: async () => ({ failed: 0 }),
	pictures: async () => [],
};

export class Canvas {
	readonly edit: Editing;
	mode = $state<CanvasMode>('browse');
	pointing = $state<Pointing>('waiting');
	picks = $state.raw<Picked[]>([]);
	readonly about = $derived<AboutPart[]>(this.picks.map((picked) => ({ id: picked.key, label: partName(picked), text: aboutPart(picked) })));

	readonly mine = $derived.by<SharedPart | null>(() => {
		const part = this.mode === 'edit' ? this.edit.chosen : this.mode === 'select' ? this.picks.at(-1) : null;
		return part ? shared(part) : null;
	});

	#peers: PeerOnPart[] = [];
	#send: (message: Record<string, unknown>) => void;
	#tools: () => readonly CanvasTool[];
	#giveUp: ReturnType<typeof setTimeout> | undefined;

	constructor(send: (message: Record<string, unknown>) => void, tools: () => readonly CanvasTool[] = () => CANVAS_MODES, api: EditingApi = NOTHING_TO_EDIT) {
		this.edit = new Editing(send, api);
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
		const before = this.mode;
		this.mode = mode;
		this.#sayMode();
		if (mode === before) return;
		if (before === 'edit') this.edit.stop();
		if (mode === 'edit') this.edit.start();
	};

	showPeers = (peers: PeerOnPart[]) => {
		if (peers.length === 0 && this.#peers.length === 0) return;
		this.#peers = peers;
		this.#sayPeers();
	};

	discuss = () => {
		const { chosen } = this.edit;
		if (chosen && !this.picks.some((one) => one.key === chosen.key)) this.picks = [...this.picks, chosen];
		this.use('browse');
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
			this.edit.ready();
			if (this.#peers.length > 0) this.#sayPeers();
			return true;
		}
		if (this.mode === 'edit' && this.edit.hear(raw)) return true;
		const picked = readPicked(raw);
		if (picked) {
			if (!this.picks.some((one) => one.key === picked.key)) this.picks = [...this.picks, picked];
			return true;
		}
		const pressed = readKey(raw);
		if (pressed) {
			if (this.mode === 'edit' && this.edit.press(pressed)) return true;
			const next = pressed.command ? null : toolFor({ key: pressed.key });
			if (next) this.use(next);
			return true;
		}
		return this.mode !== 'edit' && this.edit.hear(raw);
	};

	#sayPeers() {
		this.#send({ type: 'nomi:canvas-peers', peers: this.#peers });
	}

	#sayMode() {
		this.#send({ type: 'nomi:toolbar-mode', mode: this.mode, words: kindWords() });
	}
}
