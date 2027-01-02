import type { RenderedMessage } from '$lib/adapters/api';
import { foldBuild, isBuildCard } from './build/foldBuild';
import { wentBackOf, type WentBack } from './build/undo';
import { dayKey, dayLabel } from './dates';
import { failureOf, type Failure } from './failure';
import { handEditOf, type HandEdit } from './handEdit';
import { groupReasoning } from './reasoning';
import type { ThinkingStep } from '$lib/ui/blocks/ThinkingTimeline.svelte';
import { workingFor } from './thinking';

// The thread as it reads, from the chat's messages: a divider at each new day, where the person
// left off (the NEW divider), each message of theirs, and each reply with the thinking that led
// to it, whether it failed, and the follow-ups the crew offered after it. The latest turn (no
// message of the person's after it) is the one that can be edited or asked for again.

/** A publish that ended, drawn where it happened. `alone`: also when the chat has no message about it. */
export type Moment = { id: string; at: string; outcome: 'failed' | 'live'; alone: boolean };

export type ThreadEntry =
	| { type: 'day'; key: string; label: string }
	| { type: 'new'; count: number }
	| { type: 'user'; message: RenderedMessage; latest: boolean }
	| { type: 'edit'; message: RenderedMessage; edit: HandEdit }
	| { type: 'went_back'; message: RenderedMessage; went: WentBack }
	/** `message`: what the chat itself said about it, when it did. */
	| { type: 'moment'; moment: Moment; message: RenderedMessage | null }
	| {
			type: 'reply';
			key: string;
			message: RenderedMessage;
			lead: RenderedMessage[];
			bare: boolean;
			reasoning: string[];
			activities: ThinkingStep[];
			thinkingOnly: boolean;
			latest: boolean;
			/** When the person asked what this answers. */
			turnStart: string | null;
			failure: Failure | null;
			/** Next questions the crew offered after it, while they still apply. */
			followUps: string[];
			/** Action cards posted on their own earlier in the turn, drawn under this reply's text. */
			cards: RenderedMessage[];
			/** The text only repeats what a card already shows, so only the card is drawn. */
			quiet: boolean;
	  };

type Options = { locale: string; now: Date; timeZone?: string; newFromId: string | null; build?: boolean; moments?: Moment[] };

const suggestionsOf = (message: RenderedMessage): string[] | null => {
	const blocks = message.content_blocks ?? [];
	if (blocks.length === 0 || !blocks.every((block) => block.kind === 'suggestions')) return null;
	return blocks.flatMap((block) => {
		const items: unknown = (block as { items?: unknown }).items;
		return Array.isArray(items) ? items.filter((item): item is string => typeof item === 'string') : [];
	});
};

type Block = { kind: string; view?: unknown } & Record<string, unknown>;
export type Reply = Extract<ThreadEntry, { type: 'reply' }>;

// The cards that ask the person to do something: answer, pick, fill in, approve, connect.
const ACTION_KINDS = new Set(['questions', 'approval_request', 'workspace_connect', 'connector_connect']);
const ACTION_VIEWS = new Set(['decision', 'form', 'selection', 'cart', 'boundary']);
// A card with fewer names than this can't be told apart from a sentence that happens to use one.
const MIN_LABELS = 2;

const blocksOf = (message: RenderedMessage): Block[] => (message.content_blocks ?? []) as Block[];
const isAction = (block: Block) => ACTION_KINDS.has(block.kind) || (block.kind === 'view' && ACTION_VIEWS.has(String(block.view)));
const hasAction = (message: RenderedMessage) => blocksOf(message).some(isAction);
// Images Sora made post one message each, a plain line ("An image (4:5)") under the picture.
const isImageOnly = (message: RenderedMessage) => blocksOf(message).length > 0 && blocksOf(message).every((block) => block.kind === 'image');
const names = (value: unknown, field: string): string[] =>
	Array.isArray(value) ? value.map((item) => (item as Record<string, unknown>)?.[field]).filter((name): name is string => typeof name === 'string' && name.trim() !== '') : [];

/** The names an action card shows the person: its options, items or fields. */
function cardLabels(block: Block): string[] {
	if (block.kind === 'questions') return (Array.isArray(block.questions) ? block.questions : []).flatMap((question) => names((question as Block).options, 'label'));
	if (block.kind !== 'view') return [];
	switch (block.view) {
		case 'decision':
			return names(block.options, 'label');
		case 'selection':
		case 'cart':
			return names(block.items, 'name');
		case 'boundary':
			return names(block.alternatives, 'title');
		case 'form':
			return names(block.fields, 'label');
		default:
			return [];
	}
}

const plain = (text: string) => text.toLowerCase().replace(/\s+/g, ' ');

/** Whether the text only says again what one of the cards shows: it names every option on it. */
export function repeatsCard(text: string, cards: RenderedMessage[]): boolean {
	const said = plain(text);
	if (!said.trim()) return false;
	return cards.some((card) =>
		blocksOf(card)
			.filter(isAction)
			.some((block) => {
				const labels = cardLabels(block);
				return labels.length >= MIN_LABELS && labels.every((label) => said.includes(plain(label.trim())));
			}),
	);
}

// An action card the crew posted on its own (as a tool ran) moves under the reply that follows it
// from the same crew member in the same turn: the person reads what was said, then acts on it.
function foldCards(entries: ThreadEntry[]): ThreadEntry[] {
	const out: ThreadEntry[] = [];
	const held: Reply[] = [];
	// Images posted one after another by the same member stay one set, even before a reply follows.
	const release = () => {
		for (const card of held.splice(0)) {
			const last = out.at(-1);
			if (last?.type === 'reply' && isImageOnly(card.message) && isImageOnly(last.message) && last.message.agent_display_name === card.message.agent_display_name) {
				last.cards = [...last.cards, last.message];
				last.message = card.message;
				last.reasoning = [...last.reasoning, ...card.reasoning];
			} else out.push(card);
		}
	};
	for (const entry of entries) {
		if (entry.type === 'user' || entry.type === 'day') release();
		if (entry.type !== 'reply') {
			out.push(entry);
			continue;
		}
		const { message } = entry;
		if (!entry.failure && !entry.thinkingOnly && (hasAction(message) || isImageOnly(message))) {
			held.push(entry);
			continue;
		}
		const mine = held.filter((card) => card.message.agent_display_name === message.agent_display_name);
		if (mine.length && !entry.failure && !entry.thinkingOnly && message.content.trim()) {
			for (const card of mine) held.splice(held.indexOf(card), 1);
			entry.reasoning = [...mine.flatMap((card) => card.reasoning), ...entry.reasoning];
			entry.cards = mine.map((card) => card.message);
		}
		release();
		out.push(entry);
	}
	release();
	// A to-do list's text is only its fallback ("📋 To-do list: [~] …"): the card shows it.
	for (const entry of out) if (entry.type === 'reply') entry.quiet = isBuildCard(entry.message) || isImageOnly(entry.message) || repeatsCard(entry.message.content, [entry.message, ...entry.cards]);
	return out;
}

// The server says a publish ended right after it ended, so its message is the closest one in time.
const SAID_WITHIN_MS = 5 * 60_000;

function saidAbout(messages: RenderedMessage[], moments: Moment[]): Map<string, Moment> {
	const pairs = messages.flatMap((message) => {
		const event = blocksOf(message).find((block) => block.kind === 'project_event' && block.event === 'deploy' && block.environment === 'production');
		if (!event) return [];
		return moments
			.filter((moment) => (moment.outcome === 'live') === (event.ok === true))
			.map((moment) => ({ message, moment, apart: Math.abs(Date.parse(message.created_at) - Date.parse(moment.at)) }))
			.filter((pair) => pair.apart <= SAID_WITHIN_MS);
	});
	const said = new Map<string, Moment>();
	const placed = new Set<string>();
	for (const { message, moment } of pairs.sort((a, b) => a.apart - b.apart)) {
		if (said.has(message.id) || placed.has(moment.id)) continue;
		said.set(message.id, moment);
		placed.add(moment.id);
	}
	return said;
}

export function threadEntries(messages: RenderedMessage[], { locale, now, timeZone, newFromId, build = false, moments = [] }: Options): ThreadEntry[] {
	const items = groupReasoning(messages);
	const lastUser = items.findLastIndex((item) => item.message.sender === 'user');
	const newAt = newFromId === null ? -1 : items.findIndex((item) => item.message.id === newFromId);
	const entries: ThreadEntry[] = [];
	let day = '';
	let turnStart: string | null = null;

	const said = saidAbout(messages, moments);
	const unsaid = moments.filter((moment) => moment.alone && ![...said.values()].includes(moment)).sort((a, b) => Date.parse(a.at) - Date.parse(b.at));
	const startDay = (at: string) => {
		const key = dayKey(at, timeZone);
		if (key === day) return;
		day = key;
		entries.push({ type: 'day', key, label: dayLabel(at, locale, now, timeZone) });
	};
	const placeUnsaid = (before: number) => {
		while (unsaid.length && Date.parse(unsaid[0].at) < before) {
			const moment = unsaid.shift()!;
			startDay(moment.at);
			entries.push({ type: 'moment', moment, message: null });
		}
	};

	items.forEach((item, index) => {
		const { message } = item;
		placeUnsaid(Date.parse(message.created_at));
		startDay(message.created_at);
		if (index === newAt) entries.push({ type: 'new', count: items.length - newAt });
		const latest = index >= lastUser;
		if (message.sender === 'user') {
			turnStart = message.created_at;
			entries.push({ type: 'user', message, latest });
			return;
		}
		const edit = handEditOf(message);
		if (edit) return void entries.push({ type: 'edit', message, edit });
		const went = wentBackOf(message);
		if (went) return void entries.push({ type: 'went_back', message, went });
		const moment = said.get(message.id);
		if (moment?.outcome === 'failed') return void entries.push({ type: 'moment', moment, message });
		const offered = suggestionsOf(message);
		if (offered) {
			const before = entries.findLast((entry) => entry.type === 'reply' || (entry.type === 'moment' && entry.moment.outcome === 'failed'));
			if (before?.type === 'reply') before.followUps = latest ? offered : [];
			return;
		}
		const failure = failureOf(message);
		if (failure) {
			const prev = entries.at(-1);
			if (prev?.type === 'reply' && prev.failure) entries.pop();
		}
		entries.push({ type: 'reply', key: message.id, message, lead: [], bare: false, reasoning: item.reasoning, activities: item.activities, thinkingOnly: item.thinkingOnly, latest, turnStart, failure, followUps: [], cards: [], quiet: false });
		if (moment) entries.push({ type: 'moment', moment, message });
	});
	placeUnsaid(Infinity);
	return foldCards(build ? foldBuild(entries) : entries);
}

/** How long a reply took after the person asked: "9s", "2m 5s". */
export function turnDuration(askedAt: string | null, repliedAt: string): string | undefined {
	if (!askedAt) return undefined;
	return workingFor(Date.parse(repliedAt) - Date.parse(askedAt));
}

export type SavedWork = { reasoning: string[]; activities: ThinkingStep[] };

export function withLiveWork(entries: ThreadEntry[], live: string[]): { shown: ThreadEntry[]; saved: Record<string, SavedWork> } {
	const asked = entries.findLastIndex((entry) => entry.type === 'user');
	const saved: Record<string, SavedWork> = {};
	const shown = entries.filter((entry, index) => {
		if (index <= asked || entry.type !== 'reply' || !entry.thinkingOnly) return true;
		const agent = entry.message.agent_display_name ?? 'Nomi';
		if (!live.includes(agent)) return true;
		saved[agent] = { reasoning: entry.reasoning, activities: entry.activities };
		return false;
	});
	const last = shown.at(-1);
	const agent = last?.type === 'reply' && last.bare ? (last.message.agent_display_name ?? 'Nomi') : null;
	if (last?.type === 'reply' && agent !== null && live.includes(agent)) {
		saved[agent] = { reasoning: last.reasoning, activities: last.activities };
		shown[shown.length - 1] = { ...last, reasoning: [], activities: [] };
	}
	return { shown, saved };
}

export const allSteps = (saved: ThinkingStep[], live: ThinkingStep[]): ThinkingStep[] => [
	...saved.filter((step) => !live.some((now) => now.kind === step.kind && now.target === step.target)),
	...live,
];
