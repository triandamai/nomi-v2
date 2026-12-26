import { hexOf, darkOf, themeCss, withSet, type Theme, type ThemeSet } from './theme';
import { isSafeImage, isSafeLink, oneLine, TEXT_MAX, type Change, type Edit, type Look, type SaveAnswer, type StyleSet, type Why } from './edits';
import { readAsked, readDragged, readLayers, readPicked, readTyped, readWhere, type Layer, type Picked, type Place, type Where } from './bridge';
import { choiceOf, currentOf, shapeOf, type Css, type Screens, type StyleId } from './styles';
import { pagePath, partName } from './words';

type Asked = Pick<Picked, 'at' | 'tag' | 'text' | 'href' | 'src'>;
export type EditingApi = {
	look: (asked: Asked) => Promise<Look | null>;
	theme: () => Promise<Theme | null>;
	save: (page: string, edits: Edit[]) => Promise<SaveAnswer | { failed: number }>;
	addPicture: (chosen: File | string, from: string) => Promise<{ src: string } | { failed: number }>;
	pictures: () => Promise<Picture[]>;
	shelf?: () => Promise<Shelf | null>;
	makePicture?: (wish: Wish) => Promise<{ src: string } | { failed: number }>;
	saved?: (saved: Saved) => void;
};
export type Picture = { id: string; name: string; url: string };
export type Wish = { shows: string; like: string | null; change: boolean };
export type Shelf = { available: boolean; left: number };
export const NOT_MADE = 0;

type Draft =
	| { kind: 'text'; from: string; to: string; only: boolean }
	| { kind: 'style'; id: StyleId; value: string; was: string | null; screens: Screens }
	| { kind: 'image'; from: string | null; to: string; alt: string | null }
	| { kind: 'link'; from: string | null; to: string }
	| { kind: 'move'; steps: number }
	| { kind: 'copy' }
	| { kind: 'remove' };
type Step = { target: Picked; draft: Draft; time: number } | { target: null; draft: { kind: 'theme'; set: ThemeSet }; time: number };

export type Unsaved = { id: string; target: Picked | null; change: Change; item: Record<string, unknown> | null };
export type RefusedEdit = { id: string; why: Why; part: string; unsaved: Unsaved };
export type Saved = { version: number | null; before: number | null; count: number };

const SAME_MOVE_MS = 700;
const WHERE_TIMEOUT_MS = 1500;
const THEME = 'theme';

const groupOf = ({ target, draft }: Step): string => (target === null ? THEME : draft.kind === 'style' ? `${target.key}|style|${draft.screens}` : `${target.key}|${draft.kind}`);
const slotOf = (step: Step): string => (step.draft.kind === 'style' ? `${groupOf(step)}|${step.draft.id}` : groupOf(step));

function addTheme(one: ThemeSet, two: ThemeSet): ThemeSet {
	const colours = { ...one.colours, ...two.colours };
	return { ...one, ...two, ...(Object.keys(colours).length > 0 && { colours }) };
}

function joined(before: Step | undefined, step: Step): Step | null {
	const one = before?.draft;
	const two = step.draft;
	if (two.kind === 'theme') {
		const set = addTheme(one?.kind === 'theme' ? one.set : {}, two.set);
		return Object.values(set).some(Boolean) ? { ...step, target: null, draft: { kind: 'theme', set } } : null;
	}
	const target = step.target as Picked;
	switch (two.kind) {
		case 'text': {
			const from = one?.kind === 'text' ? one.from : two.from;
			return from === two.to ? null : { ...step, target, draft: { ...two, from } };
		}
		case 'image':
		case 'link': {
			const from = one?.kind === two.kind ? one.from : two.from;
			return from === two.to ? null : { ...step, target, draft: { ...two, from } };
		}
		case 'style': {
			const was = one?.kind === 'style' ? one.was : two.was;
			return was === two.value && two.screens === 'all' ? null : { ...step, target, draft: { ...two, was } };
		}
		case 'move': {
			const steps = two.steps + (one?.kind === 'move' ? one.steps : 0);
			return steps === 0 ? null : { ...step, target, draft: { kind: 'move', steps } };
		}
		default:
			return step;
	}
}

function fold(steps: Step[]): Map<string, Step> {
	const kept = new Map<string, Step>();
	for (const step of steps) {
		const { target, draft } = step;
		if (target && draft.kind === 'remove') for (const [slot, other] of kept) if (other.target?.key === target.key) kept.delete(slot);
		if (target && draft.kind === 'style' && draft.screens === 'all') for (const screens of ['phone', 'large']) kept.delete(`${target.key}|style|${screens}|${draft.id}`);
		const slot = slotOf(step);
		const next = joined(kept.get(slot), step);
		if (next) kept.set(slot, next);
		else kept.delete(slot);
	}
	return kept;
}

export class Editing {
	chosen = $state.raw<Picked | null>(null);
	look = $state.raw<Look | null>(null);
	theme = $state.raw<Theme | null>(null);
	themeRead = $state(false);
	layers = $state.raw<Layer[]>([]);
	used = $state.raw<string[]>([]);
	screens = $state<Screens>('all');
	saving = $state(false);
	problem = $state<number | null>(null);
	adding = $state(false);
	making = $state<string | null>(null);
	refused = $state.raw<RefusedEdit[]>([]);

	#on = false;
	#steps = $state.raw<Step[]>([]);
	#send: (message: Record<string, unknown>) => void;
	#api: EditingApi;
	#asks = new Map<string, (where: { spots: Where; past: Where }) => void>();
	#ask = 0;

	readonly #kept = $derived(fold(this.#steps));
	readonly themeSet = $derived.by<ThemeSet>(() => {
		const step = this.#kept.get(THEME);
		return step?.draft.kind === 'theme' ? step.draft.set : {};
	});
	readonly themeNow = $derived<Theme | null>(this.theme && withSet(this.theme, this.themeSet));
	readonly palette = $derived<Css>(Object.fromEntries((this.themeNow?.colours ?? []).map((colour) => [colour.name, colour.light])));
	readonly unsaved = $derived<Unsaved[]>(this.#group());
	readonly count = $derived(this.unsaved.length);
	readonly differs = $derived<StyleId[]>(this.#differing());
	readonly text = $derived(this.#text());
	readonly picture = $derived(this.#address('image'));
	readonly link = $derived(this.#address('link'));
	readonly hidden = $derived(this.#isHidden());
	readonly moved = $derived(this.#moved());

	constructor(send: (message: Record<string, unknown>) => void, api: EditingApi) {
		this.#send = send;
		this.#api = api;
	}

	start = () => {
		this.#on = true;
		this.#show();
		this.askLayers();
		void this.readTheme();
	};

	stop = () => {
		this.#on = false;
		this.chosen = null;
		this.look = null;
		this.screens = 'all';
	};

	ready = () => {
		this.#show();
		if (this.chosen) this.#send({ type: 'nomi:canvas-keep', keys: [this.chosen.key], parts: [this.#place(this.chosen)] });
		if (this.#on) this.askLayers();
	};

	readTheme = async () => {
		const theme = await this.#api.theme();
		if (theme || !this.themeRead) this.theme = theme;
		this.themeRead = true;
	};

	askLayers = () => this.#send({ type: 'nomi:canvas-layers' });

	hear = (raw: unknown): boolean => {
		const picked = readPicked(raw);
		if (picked) return this.#choose(picked);
		const typed = readTyped(raw);
		if (typed) {
			if (typed.key === this.chosen?.key) this.setText(typed.to);
			return true;
		}
		const where = readWhere(raw);
		if (where) {
			this.#asks.get(where.ask)?.(where);
			return true;
		}
		const seen = readLayers(raw);
		if (seen) {
			this.layers = seen.layers;
			this.used = seen.colours;
			return true;
		}
		const dragged = readDragged(raw);
		if (dragged) {
			if (dragged.key === this.chosen?.key) this.move(dragged.steps);
			return true;
		}
		const asked = readAsked(raw);
		if (asked) this.typeInPlace();
		return asked !== null;
	};

	press = ({ key, command, shift }: { key: string; command: boolean; shift: boolean }): boolean => {
		if (command && key.toLowerCase() === 'z' && !shift) return this.undo(), true;
		if (command && key.toLowerCase() === 's') return void this.save(), true;
		if (command) return false;
		if (key === 'Escape' && this.chosen) return this.clear(), true;
		if ((key === 'Delete' || key === 'Backspace') && this.chosen) return this.remove(), true;
		if (key === 'Enter' && this.chosen) return this.typeInPlace(), true;
		return false;
	};

	pick = (key: string) => this.#send({ type: 'nomi:canvas-pick', key });
	pickOuter = () => this.chosen && this.#send({ type: 'nomi:canvas-pick', key: this.chosen.key, outer: true });
	hover = (key: string | null) => this.#send({ type: 'nomi:canvas-hover', key });
	typeInPlace = () => {
		if (this.chosen && this.look?.text === 'fixed') this.#send({ type: 'nomi:canvas-type', key: this.chosen.key });
	};

	clear = () => {
		this.chosen = null;
		this.look = null;
		this.#send({ type: 'nomi:canvas-keep', keys: [] });
	};

	setText = (typed: string) => {
		const to = oneLine(typed).slice(0, TEXT_MAX);
		if (!this.chosen || !to || this.look?.text !== 'fixed') return;
		this.#add({ kind: 'text', from: oneLine(this.#before('text') ?? this.chosen.text ?? ''), to, only: this.look.one });
	};

	setStyle = (id: StyleId, value: string) => {
		if (!this.chosen || !this.look?.style || !choiceOf(id, value)) return;
		const was = id === 'show' ? (this.look.hiddenOn === null ? 'yes' : 'no') : this.valueOf(id);
		this.#add({ kind: 'style', id, value, was, screens: this.look.bySize ? this.screens : 'all' });
	};

	sameEverywhere = (id: StyleId) => {
		const value = id === 'show' ? 'yes' : this.valueOf(id);
		if (!this.chosen || value === null) return;
		this.#add({ kind: 'style', id, value, was: null, screens: 'all' });
	};

	hide = (hidden: boolean) => this.setStyle('show', hidden ? 'no' : 'yes');

	setPicture = (to: string, alt: string | null = null) => {
		if (this.chosen && this.look?.picture && isSafeImage(to)) this.#add({ kind: 'image', from: this.#before('image') ?? this.chosen.src, to, alt });
	};

	addPicture = async (chosen: File | string): Promise<number | null> => {
		const target = this.chosen;
		if (!target || this.adding) return null;
		this.adding = true;
		const added = await this.#api.addPicture(chosen, target.at && 'path' in target.at ? target.at.path : '');
		this.adding = false;
		if ('failed' in added) return added.failed;
		if (this.chosen?.key === target.key) this.setPicture(added.src);
		return null;
	};

	pictures = () => this.#api.pictures();

	shelf = async () => (await this.#api.shelf?.()) ?? null;

	makePicture = async (shows: string, change: boolean): Promise<number | null> => {
		const target = this.chosen;
		if (!target || !this.look?.picture || this.making || !this.#api.makePicture) return null;
		const like = this.picture ?? target.src;
		this.making = target.key;
		const made = await this.#api.makePicture({ shows, like, change });
		this.making = null;
		if ('failed' in made) return made.failed;
		if (isSafeImage(made.src)) this.#push({ target, draft: { kind: 'image', from: like, to: made.src, alt: change ? null : shows }, time: Date.now() });
		return null;
	};

	setLink = (to: string) => {
		if (this.chosen && this.look?.link && isSafeLink(to)) this.#add({ kind: 'link', from: this.#before('link') ?? this.chosen.href, to });
	};

	move = (steps: number) => {
		if (this.look?.order) this.#add({ kind: 'move', steps });
	};

	copy = () => {
		if (this.look?.order) this.#add({ kind: 'copy' });
	};

	remove = () => {
		if (!this.look?.order) return;
		this.#add({ kind: 'remove' });
		this.clear();
	};

	setColour = (name: string, light: string) => {
		const before = this.theme?.colours.find((colour) => colour.name === name);
		if (before) this.#addTheme({ colours: { [name]: { light, dark: darkOf(light, before) } } });
	};

	setPair = (name: string, side: 'light' | 'dark', value: string) => {
		const now = this.themeNow?.colours.find((colour) => colour.name === name);
		if (now) this.#addTheme({ colours: { [name]: { light: now.light, dark: now.dark, [side]: value } } });
	};

	setTheme = (set: Omit<ThemeSet, 'colours'>) => this.#addTheme(set);

	undo = () => {
		if (this.#steps.length === 0) return;
		this.#steps = this.#steps.slice(0, -1);
		this.#show();
	};

	discard = () => {
		this.#steps = [];
		this.refused = [];
		this.problem = null;
		this.#show();
	};

	drop = (id: string) => {
		this.#steps = this.#steps.filter((step) => groupOf(step) !== id);
		this.refused = this.refused.filter((one) => one.id !== id);
		this.#show();
	};

	valueOf = (id: StyleId): string | null => {
		const drafted = this.#drafted(id, this.screens) ?? this.#drafted(id, 'all');
		if (drafted) return drafted;
		if (!this.chosen || id === 'show') return null;
		const { looks } = this.chosen;
		if (id === 'color' || id === 'background') return this.#colourName(looks[id === 'color' ? 'color' : 'background-color']);
		return currentOf(id, looks);
	};

	save = async (): Promise<void> => {
		if (this.saving || this.count === 0) return;
		this.saving = true;
		this.problem = null;
		const [steps, unsaved] = [this.#steps, this.unsaved];
		const { spots, past } = await this.#where([...new Set(unsaved.flatMap(({ target }) => (target ? [target.key] : [])))]);
		const edits = unsaved.flatMap(({ id, target, change }): Edit[] => {
			const at: Place | null = target ? (spots[target.key] ?? target.at) : this.theme && { path: this.theme.path, line: 1, column: 0 };
			if (!at) return [];
			return [{ id, at, tag: target?.tag ?? THEME, change: change.kind === 'move' && target ? { ...change, past: past[target.key] ?? null } : change }];
		});
		const page = pagePath(unsaved.find(({ target }) => target)?.target?.page ?? '/');
		const answer = await this.#api.save(page, edits);
		this.saving = false;
		if ('failed' in answer) return void (this.problem = answer.failed);
		this.#keepUnsaved(steps, new Set(answer.saved));
		const unplaced = unsaved.filter(({ id }) => !edits.some((edit) => edit.id === id)).map(({ id }) => ({ id, why: 'not_supported' as const }));
		this.refused = [...answer.refused, ...unplaced].flatMap(({ id, why }) => {
			const one = unsaved.find((other) => other.id === id);
			return one ? [{ id, why, part: one.target ? partName(one.target) : THEME, unsaved: one }] : [];
		});
		this.#send({ type: 'nomi:canvas-settle', ids: answer.saved });
		if (answer.saved.includes(THEME)) await this.readTheme();
		this.#show();
		this.askLayers();
		if (answer.saved.length > 0) this.#api.saved?.({ version: answer.version, before: answer.before, count: answer.saved.length });
	};

	#keepUnsaved(sent: Step[], saved: Set<string>) {
		const done = new Map([...fold(sent)].filter(([, step]) => saved.has(groupOf(step))));
		const later = this.#steps.filter((step) => !sent.includes(step));
		this.#steps = [...this.#steps.filter((step) => sent.includes(step) && !saved.has(groupOf(step))), ...later].map((step) => {
			const before = done.get(slotOf(step))?.draft;
			const { target, draft } = step;
			if (!before || !target) return step;
			if (draft.kind === 'text' && before.kind === 'text') return { ...step, target, draft: { ...draft, from: before.to } };
			if (draft.kind === 'image' && before.kind === 'image') return { ...step, target, draft: { ...draft, from: before.to } };
			if (draft.kind === 'link' && before.kind === 'link') return { ...step, target, draft: { ...draft, from: before.to } };
			return step;
		});
		const chosen = this.chosen;
		if (!chosen) return;
		const said = (kind: 'text' | 'image' | 'link') => {
			const draft = done.get(`${chosen.key}|${kind}`)?.draft;
			return draft && 'to' in draft ? draft.to : null;
		};
		this.chosen = { ...chosen, text: said('text') ?? chosen.text, src: said('image') ?? chosen.src, href: said('link') ?? chosen.href };
	}

	#choose(picked: Picked): boolean {
		const same = this.chosen?.key === picked.key;
		this.chosen = picked;
		if (same && this.look) return true;
		this.look = null;
		const asked = { at: picked.at, tag: picked.tag, text: this.#before('text') ?? picked.text, href: this.#before('link') ?? picked.href, src: this.#before('image') ?? picked.src };
		void this.#api.look(asked).then((look) => {
			if (this.chosen?.key === picked.key) this.look = look ?? { text: 'none', one: false, style: false, bySize: false, differs: [], hiddenOn: null, link: false, picture: false, up: 0, down: 0, order: false, fromData: false };
		});
		return true;
	}

	#add(draft: Draft) {
		if (this.chosen) this.#push({ target: this.chosen, draft, time: Date.now() });
	}

	#addTheme(set: ThemeSet) {
		if (this.theme) this.#push({ target: null, draft: { kind: 'theme', set }, time: Date.now() });
	}

	#push(step: Step) {
		const last = this.#steps.at(-1);
		const sliding = last && slotOf(last) === slotOf(step) && step.time - last.time < SAME_MOVE_MS && (step.draft.kind === 'style' ? step.draft.id === 'color' || step.draft.id === 'background' : step.draft.kind === 'theme' || step.draft.kind === 'text');
		const next = sliding ? (joined(last, step) ?? step) : step;
		this.#steps = [...(sliding ? this.#steps.slice(0, -1) : this.#steps), next];
		this.refused = this.refused.filter((one) => one.id !== groupOf(step));
		this.#show();
	}

	#show() {
		const items = this.unsaved.flatMap(({ item }) => (item ? [item] : []));
		this.#send({ type: 'nomi:canvas-render', items });
		this.#send({ type: 'nomi:canvas-theme', css: this.theme ? themeCss(this.theme, this.themeSet) : '' });
	}

	#place = (target: Picked) => ({ key: target.key, at: target.at, tag: target.tag, nth: target.nth });

	#group(): Unsaved[] {
		const groups = new Map<string, Step[]>();
		for (const step of this.#kept.values()) groups.set(groupOf(step), [...(groups.get(groupOf(step)) ?? []), step]);
		return [...groups].map(([id, steps]) => this.#unsaved(id, steps));
	}

	#unsaved(id: string, steps: Step[]): Unsaved {
		const [{ target, draft }] = steps;
		if (target === null) return { id, target, change: draft as Change, item: null };
		const item = { id, ...this.#place(target) };
		switch (draft.kind) {
			case 'text':
				return { id, target, change: { kind: 'text', from: draft.from, to: draft.to }, item: { ...item, text: draft.to, only: draft.only } };
			case 'image':
				return { id, target, change: draft, item: { ...item, values: { src: draft.to, srcset: null, ...(draft.alt !== null && { alt: draft.alt }) } } };
			case 'link':
				return { id, target, change: draft, item: { ...item, values: { href: draft.to } } };
			case 'move':
				return { id, target, change: draft, item: { ...item, move: draft.steps } };
			case 'copy':
				return { id, target, change: draft, item: { ...item, copy: true } };
			case 'remove':
				return { id, target, change: draft, item: { ...item, hidden: true } };
			case 'style': {
				const shape = shapeOf(target.tag, target.looks);
				const styles = steps.flatMap((step) => (step.draft.kind === 'style' ? [step.draft] : []));
				const css = Object.assign({}, ...styles.map((style) => (style.id === 'show' && style.value === 'yes' ? { display: 'revert' } : choiceOf(style.id, style.value)?.css(shape, this.palette))));
				const set = Object.fromEntries(styles.map((style) => [style.id, style.value])) as StyleSet;
				return { id, target, change: { kind: 'style', set, screens: draft.screens, shape }, item: { ...item, css, screens: draft.screens } };
			}
		}
	}

	#where(keys: string[]): Promise<{ spots: Where; past: Where }> {
		if (keys.length === 0) return Promise.resolve({ spots: {}, past: {} });
		const ask = String(++this.#ask);
		return new Promise((resolve) => {
			const answer = (where: { spots: Where; past: Where }) => {
				clearTimeout(late);
				this.#asks.delete(ask);
				resolve(where);
			};
			const late = setTimeout(() => answer({ spots: {}, past: {} }), WHERE_TIMEOUT_MS);
			this.#asks.set(ask, answer);
			this.#send({ type: 'nomi:canvas-where', ask, keys });
		});
	}

	#draftOf(kind: 'text' | 'image' | 'link') {
		const draft = this.chosen ? this.#kept.get(`${this.chosen.key}|${kind}`)?.draft : undefined;
		return draft && 'to' in draft ? draft : null;
	}

	#before(kind: 'text' | 'image' | 'link'): string | null {
		return this.#draftOf(kind)?.from ?? null;
	}

	#text(): string {
		return this.#draftOf('text')?.to ?? this.chosen?.text ?? '';
	}

	#address(kind: 'image' | 'link'): string {
		return this.#draftOf(kind)?.to ?? (kind === 'image' ? this.chosen?.src : this.chosen?.href) ?? '';
	}

	#drafted(id: StyleId, screens: Screens): string | null {
		const draft = this.chosen ? this.#kept.get(`${this.chosen.key}|style|${screens}|${id}`)?.draft : undefined;
		return draft?.kind === 'style' ? draft.value : null;
	}

	#moved(): number {
		const draft = this.chosen ? this.#kept.get(`${this.chosen.key}|move`)?.draft : undefined;
		return draft?.kind === 'move' ? draft.steps : 0;
	}

	#isHidden(): boolean {
		const drafted = this.#drafted('show', this.screens) ?? this.#drafted('show', 'all');
		return drafted ? drafted === 'no' : this.look?.hiddenOn === 'all' || (this.look?.hiddenOn ?? null) === this.screens;
	}

	#differing(): StyleId[] {
		const drafts = this.chosen ? [...this.#kept.values()].flatMap(({ target, draft }) => (target?.key === this.chosen?.key && draft.kind === 'style' ? [draft] : [])) : [];
		const same = new Set(drafts.filter((draft) => draft.screens === 'all').map((draft) => draft.id));
		return [...new Set([...(this.look?.differs ?? []).filter((id) => !same.has(id)), ...drafts.filter((draft) => draft.screens !== 'all').map((draft) => draft.id)])];
	}

	#colourName(value: string | undefined): string {
		if (!value || /^rgba\(.+,\s*0\)$|^transparent$/.test(value)) return 'transparent';
		const hex = hexOf(value) ?? '#000000';
		return this.themeNow?.colours.find((colour) => colour.light === hex && this.theme?.classes.includes(colour.name))?.name ?? hex;
	}
}
