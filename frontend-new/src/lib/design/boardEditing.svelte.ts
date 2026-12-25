import { applyBoardEdits, boardColours, readBoardParts, type BoardEdit, type BoardPart } from './boardEdits';

type Prop = 'text' | 'fill';
type Step = { part: BoardPart; prop: Prop; was: string | null; value: string; time: number };

export const BOARD_TEXT_MAX = 2000;
const SAME_CHANGE_MS = 700;
const UNREACHABLE = 0;

const slotOf = ({ part, prop }: Pick<Step, 'part' | 'prop'>): string => `${part.id}|${prop}`;

function fold(steps: Step[]): Map<string, Step> {
	const kept = new Map<string, Step>();
	for (const step of steps) {
		const slot = slotOf(step);
		const was = kept.has(slot) ? kept.get(slot)!.was : step.was;
		if (was === step.value) kept.delete(slot);
		else kept.set(slot, { ...step, was });
	}
	return kept;
}

export class BoardEditing {
	saving = $state(false);
	problem = $state<number | null>(null);
	readonly refused = [];

	#sessionId: string;
	#version: number;
	#savedAs: number | null = null;
	#base = $state.raw('');
	#isNewest = $state(true);
	#chosen = $state.raw<string | null>(null);
	#steps = $state.raw<Step[]>([]);

	readonly #kept = $derived([...fold(this.#steps).values()]);
	readonly #edits = $derived(this.#kept.map(({ part, prop, value }): BoardEdit => ({ screen: part.screen, part: part.part, [prop]: value })));
	readonly count = $derived(this.#kept.length);
	readonly json = $derived(applyBoardEdits(this.#base, this.#edits).json);
	readonly #parts = $derived(readBoardParts(this.json));
	readonly part = $derived<BoardPart | null>((this.#chosen !== null && this.#parts.get(this.#chosen)) || null);
	readonly colours = $derived(this.part ? boardColours(this.#base, this.part.screen) : []);

	constructor(sessionId: string, version: number) {
		this.#sessionId = sessionId;
		this.#version = version;
	}

	show = (json: string, isNewest: boolean) => {
		if (json !== this.#base) {
			this.#base = json;
			this.#savedAs = null;
		}
		if (this.count === 0) this.#isNewest = isNewest;
	};

	choose = (id: string | null) => {
		this.#chosen = id;
	};

	chooseOuter = () => {
		if (this.part?.outer) this.#chosen = this.part.outer;
	};

	setText = (text: string) => {
		if (this.part?.kind === 'text') this.#add('text', this.part.text, text.slice(0, BOARD_TEXT_MAX));
	};

	setFill = (fill: string) => {
		if (this.part && this.part.kind !== 'other') this.#add('fill', this.part.fill, fill);
	};

	undo = () => {
		this.#steps = this.#steps.slice(0, -1);
	};

	discard = () => {
		this.#steps = [];
		this.problem = null;
	};

	drop = () => undefined;

	targetFor = (newest: number): number => (this.#isNewest ? Math.max(newest, this.#savedAs ?? this.#version) : (this.#savedAs ?? this.#version));

	save = async (newest: number, fetchFn: typeof fetch = fetch): Promise<number | null> => {
		if (this.saving || this.count === 0) return null;
		this.saving = true;
		this.problem = null;
		const [steps, json] = [this.#steps, this.json];
		const response = await fetchFn(`/chat/${encodeURIComponent(this.#sessionId)}/api/design/edit`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ version: this.targetFor(newest), edits: this.#edits }),
		}).catch(() => null);
		const saved = response?.ok ? ((await response.json().catch(() => null)) as { version?: number } | null) : null;
		this.saving = false;
		if (typeof saved?.version !== 'number') {
			this.problem = response?.status ?? UNREACHABLE;
			return null;
		}
		this.#base = json;
		this.#savedAs = saved.version;
		this.#steps = this.#steps.filter((step) => !steps.includes(step));
		return saved.version;
	};

	#add(prop: Prop, was: string | null, value: string) {
		if (!this.part || value === was) return;
		const step: Step = { part: this.part, prop, was, value, time: Date.now() };
		const last = this.#steps.at(-1);
		const isSameChange = last !== undefined && slotOf(last) === slotOf(step) && step.time - last.time < SAME_CHANGE_MS;
		this.#steps = isSameChange ? [...this.#steps.slice(0, -1), { ...step, was: last.was }] : [...this.#steps, step];
	}
}

const boards = new Map<string, BoardEditing>();

export function boardEditing(sessionId: string, version: number): BoardEditing {
	const key = `${sessionId}:${version}`;
	if (!boards.has(key)) $effect.root(() => void boards.set(key, new BoardEditing(sessionId, version)));
	return boards.get(key)!;
}
