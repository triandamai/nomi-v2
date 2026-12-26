import { m } from '$lib/paraglide/messages';
import type { CrewId } from '$lib/ds/agents/crew';
import type { ClarifyQuestion } from '$lib/ds/chat/clarify';
import type { Cell } from '$lib/ds/chat/table';
import type { RenderedMessage } from './api';
import { buildReady, planParts, type BuildReady, type PlanParts } from './build';
import { crewIdOf } from './chat';

// What a reply carries beyond its text (its content blocks, the pages it read, the memories it
// used or saved), turned into the design system's cards: one item per thing to draw, in the
// order the reply gives them. The thread itself handles thinking, failures, the quota notice and
// follow-ups, so those are left out here. A view the design system doesn't draw yet comes back as
// `unsupported` with its name, rather than not at all. Pure: the chat page renders and acts.

type Scalar = string | number | boolean;
type Format = 'text' | 'number' | 'money' | 'percent' | 'date' | 'date_time';

export type BlockTone = 'neutral' | 'positive' | 'negative' | 'warning';
export type BlockFormat = 'text' | 'number' | 'money' | 'percent' | 'date' | 'date_time';
export type DiffLineItem = { kind: 'context' | 'add' | 'del'; old?: number; new?: number; text: string };
export type DiffHunkItem = { header: string; lines: DiffLineItem[] };
export type DiffFileItem = { path: string; status: 'modified' | 'added' | 'deleted'; hunks: DiffHunkItem[] };
export type SourceSpanItem = { page: number; rects: [number, number, number, number][]; label: string; totalIdr?: number };

export type ReplyBlock =
	| { kind: 'clarify'; key: string; messageId: string; agent: CrewId; title: string; blocking: boolean; questions: ClarifyQuestion[]; asked: string[]; ids: string[]; answers: (string[] | null)[] }
	| { kind: 'approval'; key: string; id: string; agent: CrewId; title: string; tool: string; fields: { key: string; value: string }[]; status: 'pending' | 'approved' | 'rejected' | 'cancelled'; decidedAt?: string; resultUrl?: string; remembered?: boolean }
	| { kind: 'plan'; key: string; planId: string; agentSessionId: string; title: string; version: number; parts: PlanParts | null; started: boolean }
	| ({ kind: 'ready'; key: string } & BuildReady)
	| { kind: 'todo'; key: string; agent: CrewId; items: { text: string; state: 'done' | 'running' | 'waiting'; path?: string }[] }
	| { kind: 'list'; key: string; title: string; style: 'bullet' | 'numbered' | 'check'; items: { title: string; detail?: string; meta?: string; done?: boolean; href?: string }[] }
	| { kind: 'table'; key: string; title: string; columns: string[]; rows: Cell[][]; source?: string }
	| { kind: 'comparison'; key: string; title: string; options: string[]; rows: { label: string; values: string[] }[]; recommended?: number; verdict?: string }
	| { kind: 'stepper'; key: string; title: string; steps: { title: string; detail?: string; status: 'done' | 'current' | 'upcoming' | 'failed' | 'skipped' }[] }
	| { kind: 'timeline'; key: string; title: string; events: { at: string; title: string; detail?: string }[] }
	| { kind: 'card'; key: string; eyebrow?: string; title: string; subtitle?: string; highlight?: { label: string; value: string }; fields: { label: string; value: string }[]; body?: string; link?: { label: string; href: string }; actions: { label: string; message: string }[]; tone: BlockTone }
	| { kind: 'chart'; key: string; title: string; chart: 'bar' | 'line' | 'donut'; labels: string[]; series: { name: string; values: number[] }[]; format: BlockFormat }
	| { kind: 'answer'; key: string; label?: string; value: string; detail?: string; tone: BlockTone }
	| { kind: 'decision'; key: string; question: string; options: { title: string; detail?: string; pros?: string[]; cons?: string[]; suggested?: boolean }[] }
	| { kind: 'form'; key: string; agent: CrewId; title: string; intro?: string; fields: FormField[]; submitLabel?: string }
	| { kind: 'selection'; key: string; agent: CrewId; question: string; items: { name: string; detail?: string; amount?: string }[]; selected: boolean[]; confirmLabel?: string; per?: string }
	| {
			kind: 'cart';
			key: string;
			title: string;
			store: string;
			items: { name: string; detail?: string; quantity: number; price: string; available?: boolean; swap?: string }[];
			subtotal: string;
			delivery?: string;
			total: string;
			note?: string;
			checkoutHref: string;
	  }
	| { kind: 'sources'; key: string; sources: { title: string; detail?: string; kind: 'file' | 'web'; href?: string; fileId?: string; pages?: number[]; spans?: SourceSpanItem[] }[] }
	| { kind: 'link'; key: string; href: string; host: string; title: string; description?: string; image?: string }
	| { kind: 'task'; key: string; id?: string; title: string; status: 'queued' | 'running' | 'done' | 'failed' | 'cancelled'; detail?: string; progress?: number; agent?: CrewId; eta?: string }
	| { kind: 'shell'; key: string; command: string; output?: string; exitCode?: number; cwd?: string }
	| { kind: 'code'; key: string; code: string; language?: string; file?: string }
	| { kind: 'diff'; key: string; files: DiffFileItem[] }
	| { kind: 'boundary'; key: string; title: string; reason: string; alternatives: { agent: CrewId; title: string; detail?: string; href?: string; message?: string }[] }
	| { kind: 'replies'; key: string; replies: string[] }
	| { kind: 'reminder'; key: string; id: string; title: string; notes?: string; dueAt: string; recurrence: string | null }
	| { kind: 'connect'; key: string; agent: CrewId; service: string; reason: string; provider: 'google' | 'github' | 'other'; services: string[] }
	| { kind: 'stopped'; key: string; tasks: { agent: CrewId; title: string; detail?: string; state: 'done' | 'stopped' | 'waiting' }[] }
	| { kind: 'summary'; key: string; replaced: number }
	| { kind: 'voice'; key: string; url: string; text: string }
	| { kind: 'memory_used'; key: string; facts: string[] }
	| { kind: 'memory_saved'; key: string; facts: string[]; ids: string[] }
	| { kind: 'project'; key: string; projectId: string; sessionId: string; name: string; type: 'web' | 'presentation' | 'video' }
	| { kind: 'image'; key: string; url: string; aspect: string; size: string; model: string; usd: number }
	| { kind: 'pictures'; key: string; pictures: AppPicture[] }
	| { kind: 'unsupported'; key: string; view: string };

export type AppPicture = { url: string; alt: string; state: 'waiting' | 'made' | 'failed' };

export type FormField = { key: string; label: string; type: 'text' | 'textarea' | 'number' | 'date' | 'time' | 'select' | 'multiselect' | 'checkbox'; required: boolean; options: string[]; placeholder?: string; initial?: Scalar };

type Block = Record<string, unknown> & { kind: string };
const str = (value: unknown): string | undefined => (typeof value === 'string' && value.trim() ? value : undefined);
const list = <T = Record<string, unknown>>(value: unknown): T[] => (Array.isArray(value) ? (value as T[]) : []);

/** A value as the person reads it: numbers grouped in their language, money without a symbol. */
export function shown(value: unknown, language: string, format?: Format): string {
	if (value === null || value === undefined) return '—';
	if (typeof value === 'number') {
		if (format === 'percent') return `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value)}%`;
		return new Intl.NumberFormat(language, { maximumFractionDigits: 2 }).format(value);
	}
	if (typeof value === 'boolean') return value ? '✓' : '—';
	if ((format === 'date' || format === 'date_time') && typeof value === 'string' && !Number.isNaN(Date.parse(value))) {
		return new Date(value).toLocaleString(language, format === 'date' ? { dateStyle: 'medium' } : { dateStyle: 'medium', timeStyle: 'short' });
	}
	return String(value);
}

const host = (url: string) => {
	try {
		return new URL(url).host.replace(/^www\./, '');
	} catch {
		return url;
	}
};

/** The answers to clarifying questions as one message: each question and what was picked. */
export function answersText(questions: { question: string }[], picked: string[][]): string {
	return questions.flatMap((question, index) => (picked[index]?.length ? [`${question.question} ${picked[index].join(', ')}`] : [])).join('\n');
}

/** A plan's steps, from the checklist in its markdown (`- [ ]` and `- [x]` lines). */
export function checklist(content: string | null | undefined): { text: string; done: boolean }[] {
	return (content ?? '').split('\n').flatMap((line) => {
		const match = line.match(/^\s*[-*]\s+\[([ xX])\]\s+(.+)$/);
		return match ? [{ text: match[2].trim(), done: match[1] !== ' ' }] : [];
	});
}

/** A form's answers as one message: each field's label and what was given. */
export function formText(title: string, fields: FormField[], values: Record<string, string | string[] | boolean>): string {
	const lines = fields.flatMap((field) => {
		const value = values[field.key];
		const text = Array.isArray(value) ? value.join(', ') : typeof value === 'boolean' ? (value ? '✓' : '') : (value ?? '').trim();
		return text ? [`${field.label}: ${text}`] : [];
	});
	return [title, ...lines].filter(Boolean).join('\n');
}

const titleCase = (name: string) => name.replace(/_/g, ' ').replace(/\b\w/g, (letter) => letter.toUpperCase());

const toneOf = (value: unknown): BlockTone =>
	value === 'positive' || value === 'negative' || value === 'warning' ? value : 'neutral';

const formatOf = (value: unknown): BlockFormat =>
	value === 'number' || value === 'money' || value === 'percent' || value === 'date' || value === 'date_time' ? value : 'text';

function synthDiffHunks(before: string | undefined, after: string | undefined): DiffHunkItem[] {
	const oldLines = before ? before.replace(/\n$/, '').split('\n') : [];
	const newLines = after ? after.replace(/\n$/, '').split('\n') : [];
	const lines: DiffLineItem[] = [
		...oldLines.map((text, idx) => ({ kind: 'del' as const, old: idx + 1, text })),
		...newLines.map((text, idx) => ({ kind: 'add' as const, new: idx + 1, text })),
	];
	if (!lines.length) return [];
	return [{ header: `@@ -${oldLines.length ? 1 : 0},${oldLines.length} +${newLines.length ? 1 : 0},${newLines.length} @@`, lines }];
}

function view(block: Block, key: string, agent: CrewId, language: string): ReplyBlock | null {
	switch (block.view) {
		case 'list': {
			const style = block.style === 'numbered' || block.style === 'check' ? block.style : 'bullet';
			return {
				kind: 'list',
				key,
				title: str(block.title) ?? '',
				style,
				items: list<{ title: string; detail?: string; meta?: Scalar; format?: Format; done?: boolean; url?: string }>(block.items).map((item) => ({
					title: String(item.title ?? ''),
					...(str(item.detail) && { detail: str(item.detail) }),
					...(item.meta !== undefined && item.meta !== null && { meta: shown(item.meta, language, formatOf(item.format)) }),
					...(typeof item.done === 'boolean' && { done: item.done }),
					...(str(item.url) && { href: str(item.url) }),
				})),
			};
		}
		case 'table':
			return {
				kind: 'table',
				key,
				title: str(block.title) ?? '',
				columns: list<{ label: string }>(block.columns).map((column) => column.label),
				rows: list(block.rows).map((row) => list<{ key: string; format?: Format }>(block.columns).map((column) => shown(row[column.key], language, column.format))),
			};
		case 'comparison':
			return {
				kind: 'comparison',
				key,
				title: str(block.title) ?? '',
				options: list<string>(block.options).map((opt) => String(opt)),
				rows: list<{ label: string; values: Scalar[] }>(block.rows).map((row) => ({
					label: String(row.label ?? ''),
					values: list<Scalar>(row.values).map((value) => shown(value, language)),
				})),
				...(typeof block.recommended === 'number' && { recommended: block.recommended }),
				...(str(block.verdict) && { verdict: str(block.verdict) }),
			};
		case 'stepper':
			return {
				kind: 'stepper',
				key,
				title: str(block.title) ?? '',
				steps: list<{ title: string; detail?: string; status?: string }>(block.steps).map((step) => ({
					title: String(step.title ?? ''),
					...(str(step.detail) && { detail: str(step.detail) }),
					status:
						step.status === 'done' || step.status === 'current' || step.status === 'failed' || step.status === 'skipped'
							? step.status
							: 'upcoming',
				})),
			};
		case 'timeline':
			return {
				kind: 'timeline',
				key,
				title: str(block.title) ?? '',
				events: list<{ at: string; title: string; detail?: string }>(block.events).map((ev) => ({
					at: typeof ev.at === 'string' && !Number.isNaN(Date.parse(ev.at)) && ev.at.includes('-') ? shown(ev.at, language, ev.at.includes('T') ? 'date_time' : 'date') : String(ev.at ?? ''),
					title: String(ev.title ?? ''),
					...(str(ev.detail) && { detail: str(ev.detail) }),
				})),
			};
		case 'card': {
			const hl = block.highlight as { label?: string; value?: Scalar; format?: Format } | undefined;
			const lnk = block.link as { label?: string; url?: string } | undefined;
			return {
				kind: 'card',
				key,
				...(str(block.eyebrow) && { eyebrow: str(block.eyebrow) }),
				title: String(block.title ?? ''),
				...(str(block.subtitle) && { subtitle: str(block.subtitle) }),
				...(hl && hl.value !== undefined && { highlight: { label: String(hl.label ?? ''), value: shown(hl.value, language, formatOf(hl.format)) } }),
				fields: list<{ label: string; value: Scalar; format?: Format }>(block.fields).map((field) => ({
					label: String(field.label ?? ''),
					value: shown(field.value, language, formatOf(field.format)),
				})),
				...(str(block.body) && { body: str(block.body) }),
				...(lnk && str(lnk.url) && { link: { label: str(lnk.label) ?? host(String(lnk.url)), href: String(lnk.url) } }),
				actions: list<{ label: string; message: string }>(block.actions)
					.filter((a) => str(a.label) && str(a.message))
					.map((a) => ({ label: String(a.label), message: String(a.message) })),
				tone: toneOf(block.tone),
			};
		}
		case 'chart': {
			const chart = block.chart === 'line' || block.chart === 'donut' ? block.chart : 'bar';
			return {
				kind: 'chart',
				key,
				title: str(block.title) ?? '',
				chart,
				labels: list<string>(block.labels).map((label) => String(label)),
				series: list<{ name: string; values: number[] }>(block.series).map((s) => ({
					name: String(s.name ?? ''),
					values: list<number>(s.values).map((n) => (typeof n === 'number' && Number.isFinite(n) ? n : 0)),
				})),
				format: formatOf(block.format),
			};
		}
		case 'answer':
			return {
				kind: 'answer',
				key,
				...(str(block.label) && { label: str(block.label) }),
				value: shown(block.value, language, formatOf(block.format)),
				...(str(block.detail) && { detail: str(block.detail) }),
				tone: toneOf(block.tone),
			};
		case 'decision':
			return {
				kind: 'decision',
				key,
				question: String(block.question ?? ''),
				options: list<{ label: string; detail?: string; pros?: string[]; cons?: string[]; recommended?: boolean }>(block.options).map((option) => ({
					title: option.label,
					...(str(option.detail) && { detail: option.detail }),
					...(Array.isArray(option.pros) && option.pros.length ? { pros: option.pros.map(String) } : {}),
					...(Array.isArray(option.cons) && option.cons.length ? { cons: option.cons.map(String) } : {}),
					...(option.recommended ? { suggested: true } : {}),
				})),
			};
		case 'form':
			return {
				kind: 'form',
				key,
				agent,
				title: str(block.title) ?? '',
				intro: str(block.intro),
				submitLabel: str(block.submit_label),
				fields: list<Record<string, unknown>>(block.fields).map((field) => ({
					key: String(field.key),
					label: String(field.label ?? field.key),
					type: (field.type as FormField['type']) ?? 'text',
					required: field.required === true,
					options: list<string>(field.options),
					placeholder: str(field.placeholder),
					initial: field.default as Scalar | undefined,
				})),
			};
		case 'selection': {
			const items = list<{ name: string; detail?: string; amount?: number; selected?: boolean }>(block.items);
			return {
				kind: 'selection',
				key,
				agent,
				question: String(block.question ?? ''),
				items: items.map((item) => ({ name: item.name, detail: item.detail, amount: item.amount === undefined ? undefined : shown(item.amount, language) })),
				selected: items.map((item) => item.selected === true),
				confirmLabel: str(block.confirm_label),
				per: str(block.per),
			};
		}
		case 'cart': {
			const items = list<{ name: string; detail?: string; quantity?: number; price?: number; available?: boolean; swap?: string }>(block.items);
			const subtotal = items.reduce((sum, item) => sum + (item.available === false ? 0 : (item.price ?? 0) * (item.quantity ?? 1)), 0);
			const delivery = typeof block.delivery === 'number' ? block.delivery : undefined;
			return {
				kind: 'cart',
				key,
				title: String(block.title ?? ''),
				store: String(block.store ?? ''),
				items: items.map((item) => ({
					name: item.name,
					detail: item.detail,
					quantity: item.quantity ?? 1,
					price: item.price === undefined || item.available === false ? '—' : shown(item.price * (item.quantity ?? 1), language),
					available: item.available,
					swap: item.swap,
				})),
				subtotal: shown(subtotal, language),
				delivery: delivery === undefined ? undefined : shown(delivery, language),
				total: shown(subtotal + (delivery ?? 0), language),
				note: str(block.note),
				checkoutHref: String(block.checkout_url ?? ''),
			};
		}
		case 'sources':
			return {
				kind: 'sources',
				key,
				sources: list<{
					title: string;
					url?: string;
					detail?: string;
					kind?: 'web' | 'file';
					file_id?: string;
					pages?: number[];
					spans?: { page: number; rects?: [number, number, number, number][]; label: string; total_idr?: number }[];
				}>(block.items).map((item) => ({
					title: item.title,
					detail: item.detail ?? (item.url ? host(item.url) : undefined),
					kind: item.kind ?? (item.url ? 'web' : 'file'),
					href: item.url,
					...(str(item.file_id) && { fileId: str(item.file_id) }),
					...(Array.isArray(item.pages) && item.pages.length ? { pages: item.pages.filter((p) => typeof p === 'number') } : {}),
					...(Array.isArray(item.spans) && item.spans.length
						? {
								spans: item.spans.map((span) => ({
									page: Number(span.page ?? 1),
									rects: Array.isArray(span.rects) ? span.rects : [],
									label: String(span.label ?? ''),
									...(typeof span.total_idr === 'number' && { totalIdr: span.total_idr }),
								})),
							}
						: {}),
				})),
			};
		case 'link': {
			const url = String(block.url ?? '');
			return { kind: 'link', key, href: url, host: str(block.site) ?? host(url), title: str(block.title) ?? host(url), description: str(block.description), image: str(block.image) };
		}
		case 'task': {
			const status =
				block.status === 'running' || block.status === 'done' || block.status === 'failed' || block.status === 'cancelled'
					? block.status
					: 'queued';
			return {
				kind: 'task',
				key,
				...(str(block.id) && { id: str(block.id) }),
				title: String(block.title ?? ''),
				status,
				...(str(block.detail) && { detail: str(block.detail) }),
				...(typeof block.progress === 'number' && Number.isFinite(block.progress) && { progress: Math.max(0, Math.min(1, block.progress)) }),
				...(str(block.agent) && { agent: crewIdOf(String(block.agent)) }),
				...(str(block.eta) && { eta: str(block.eta) }),
			};
		}
		case 'shell':
			return {
				kind: 'shell',
				key,
				command: String(block.command ?? ''),
				...(typeof block.output === 'string' && { output: block.output }),
				...(typeof block.exit_code === 'number' && { exitCode: block.exit_code }),
				...(str(block.cwd) && { cwd: str(block.cwd) }),
			};
		case 'code':
			return { kind: 'code', key, code: String(block.code ?? ''), language: str(block.language), file: str(block.file) };
		case 'diff': {
			const rawHunks = list<{ header: string; lines: { kind: 'context' | 'add' | 'del'; old?: number; new?: number; text: string }[] }>(block.hunks);
			const hunks = rawHunks.length
				? rawHunks.map((h) => ({
						header: String(h.header ?? ''),
						lines: list<{ kind: 'context' | 'add' | 'del'; old?: number; new?: number; text: string }>(h.lines).map((l) => ({
							kind: l.kind === 'add' || l.kind === 'del' ? l.kind : ('context' as const),
							...(typeof l.old === 'number' && { old: l.old }),
							...(typeof l.new === 'number' && { new: l.new }),
							text: String(l.text ?? ''),
						})),
					}))
				: synthDiffHunks(typeof block.before === 'string' ? block.before : undefined, typeof block.after === 'string' ? block.after : undefined);
			return {
				kind: 'diff',
				key,
				files: [{ path: String(block.path ?? ''), status: 'modified', hunks }],
			};
		}
		case 'boundary':
			return {
				kind: 'boundary',
				key,
				title: String(block.title ?? ''),
				reason: String(block.reason ?? ''),
				alternatives: list<{ title: string; detail?: string; agent?: string; message?: string; url?: string }>(block.alternatives).map((alternative) => ({
					agent: crewIdOf(alternative.agent),
					title: alternative.title,
					detail: alternative.detail,
					href: alternative.url,
					message: alternative.message,
				})),
			};
		case 'quick_replies':
			return { kind: 'replies', key, replies: list<string>(block.replies) };
		case 'suggestions':
			return { kind: 'replies', key, replies: list<string>(block.items) };
		default:
			return { kind: 'unsupported', key, view: String(block.view ?? 'view') };
	}
}

/** What a reply carries beyond its text, in order, ready for the cards that draw it. */
export function replyBlocks(message: RenderedMessage, { language }: { language: string }): ReplyBlock[] {
	const agent = crewIdOf(message.agent_display_name);
	const items: ReplyBlock[] = [];
	(message.content_blocks ?? []).forEach((raw, index) => {
		const block = raw as Block;
		const key = `${message.id}-${index}`;
		switch (block.kind) {
			case 'questions': {
				const questions = list<{ id?: string; answer?: string[] | null; question: string; helper?: string | null; options: { label: string; detail?: string | null; recommended?: boolean }[]; multiple?: boolean }>(block.questions);
				items.push({
					kind: 'clarify',
					key,
					messageId: message.id,
					agent,
					blocking: block.blocking !== false,
					ids: questions.map((question) => question.id ?? ''),
					answers: questions.map((question) => (Array.isArray(question.answer) ? question.answer : null)),
					title: str(block.intro) ?? (block.blocking === false ? '' : m.clarify_default_title()),
					asked: questions.map((question) => question.question),
					questions: questions.map((question, number) => ({
						topic: m.clarify_topic({ number: String(number + 1) }),
						title: question.question,
						...(question.helper && { helper: question.helper }),
						multiple: question.multiple === true,
						// "Something else…" on every one-of-many question: the answer goes back as text (D4).
						other: question.multiple !== true,
						options: question.options.map((option) => ({ title: option.label, ...(option.detail && { detail: option.detail }), ...(option.recommended && { recommended: true }) })),
					})),
				});
				break;
			}
			case 'approval_request':
				items.push({
					kind: 'approval',
					key,
					id: String(block.id),
					agent,
					title: String(block.description ?? block.tool_name ?? ''),
					tool: String(block.tool_name ?? ''),
					fields: Object.entries((block.input as Record<string, unknown>) ?? {}).map(([field, value]) => ({ key: field, value: typeof value === 'string' ? value : JSON.stringify(value) })),
					status: block.status === 'approved' ? 'approved' : block.status === 'denied' ? 'rejected' : block.status === 'cancelled' ? 'cancelled' : 'pending',
					...(str(block.decided_at) && { decidedAt: str(block.decided_at) }),
					...(str(block.result_url) && { resultUrl: str(block.result_url) }),
					...(block.remembered === true && { remembered: true }),
				});
				break;
			case 'file_write': {
				const prev = typeof block.previous_content === 'string' ? block.previous_content : undefined;
				const next = typeof block.content === 'string' ? block.content : '';
				items.push({
					kind: 'diff',
					key,
					files: [{ path: String(block.path ?? ''), status: prev !== undefined ? 'modified' : 'added', hunks: synthDiffHunks(prev, next) }],
				});
				break;
			}
			case 'file_writes': {
				const entries = list<{ path?: string; content?: string; previous_content?: string | null }>(block.files);
				if (entries.length) {
					items.push({
						kind: 'diff',
						key,
						files: entries.map((entry) => {
							const prev = typeof entry.previous_content === 'string' ? entry.previous_content : undefined;
							return {
								path: String(entry.path ?? ''),
								status: prev !== undefined ? ('modified' as const) : ('added' as const),
								hunks: synthDiffHunks(prev, typeof entry.content === 'string' ? entry.content : ''),
							};
						}),
					});
				}
				break;
			}
			case 'file_delete': {
				const prev = typeof block.previous_content === 'string' ? block.previous_content : undefined;
				items.push({
					kind: 'diff',
					key,
					files: [{ path: String(block.path ?? ''), status: 'deleted', hunks: synthDiffHunks(prev, undefined) }],
				});
				break;
			}
			case 'summary':
				items.push({ kind: 'summary', key, replaced: Number(block.replaced ?? 0) });
				break;
			case 'plan':
				items.push({
					kind: 'plan',
					key,
					planId: String(block.plan_id),
					agentSessionId: String(block.agent_session_id),
					title: String(block.title ?? ''),
					version: typeof block.version === 'number' ? block.version : 1,
					parts: planParts(block.parts),
					started: block.started === true,
				});
				break;
			case 'build_ready':
				items.push({ kind: 'ready', key, ...buildReady(block) });
				break;
			case 'todo_list': {
				const todo = list<{ text?: unknown; status?: unknown; path?: unknown }>(block.items).flatMap((item) => {
					const [text, path] = [str(item.text), str(item.path)];
					const state = item.status === 'done' ? ('done' as const) : item.status === 'in_progress' ? ('running' as const) : ('waiting' as const);
					return text ? [{ text, state, ...(path && { path }) }] : [];
				});
				if (todo.length) items.push({ kind: 'todo', key, agent, items: todo });
				break;
			}
			case 'table':
				items.push({
					kind: 'table',
					key,
					title: str(block.title) ?? '',
					source: str(block.source),
					columns: list<{ label: string }>(block.columns).map((column) => column.label),
					rows: list(block.rows).map((row) => list<{ key: string }>(block.columns).map((column) => shown(row[column.key], language))),
				});
				break;
			case 'view': {
				const mapped = view(block, key, agent, language);
				if (mapped) items.push(mapped);
				break;
			}
			case 'reminder':
				items.push({ kind: 'reminder', key, id: String(block.reminder_id), title: String(block.title ?? ''), ...(str(block.notes) && { notes: str(block.notes) }), dueAt: String(block.due_at ?? ''), recurrence: (block.recurrence as string | null) ?? null });
				break;
			case 'workspace_connect':
				items.push({ kind: 'connect', key, agent: crewIdOf(block.agent_type === 'workspace' ? 'Tara' : message.agent_display_name), service: list<string>(block.services).map(titleCase).join(', ') || 'Google', reason: String(block.reason ?? ''), provider: 'google', services: list<string>(block.services) });
				break;
			case 'connector_connect':
				items.push({ kind: 'connect', key, agent, service: titleCase(String(block.connector ?? '')), reason: String(block.reason ?? ''), provider: String(block.connector ?? '') === 'github' ? 'github' : 'other', services: [] });
				break;
			case 'stopped':
				items.push({
					kind: 'stopped',
					key,
					tasks: list<{ agent: string; title: string; detail?: string | null; state: 'done' | 'stopped' | 'waiting' }>(block.tasks).map((task) => ({
						agent: crewIdOf(task.agent),
						title: task.title,
						...(task.detail && { detail: task.detail }),
						state: task.state,
					})),
				});
				break;
			case 'project_link':
				items.push({ kind: 'project', key, projectId: String(block.project_id ?? ''), sessionId: String(block.session_id ?? ''), name: String(block.name ?? ''), type: block.project_type === 'presentation' || block.project_type === 'video' ? block.project_type : 'web' });
				break;
			case 'voice':
				items.push({ kind: 'voice', key, url: String(block.url ?? ''), text: String(block.text ?? '') });
				break;
			case 'app_pictures': {
				const home = `/projects/${encodeURIComponent(String(block.project_id ?? ''))}/pictures`;
				const pictures = list<{ path?: unknown; alt?: unknown; state?: unknown }>(block.pictures).flatMap(({ path, alt, state }): AppPicture[] =>
					str(path) ? [{ url: `${home}/${str(path)!.split('/').map(encodeURIComponent).join('/')}`, alt: str(alt) ?? '', state: state === 'made' || state === 'failed' ? state : 'waiting' }] : [],
				);
				if (pictures.length) items.push({ kind: 'pictures', key, pictures });
				break;
			}
			case 'image':
				items.push({ kind: 'image', key, url: String(block.url ?? ''), aspect: String(block.aspect ?? ''), size: String(block.size ?? ''), model: String(block.model ?? ''), usd: Number(block.usd ?? 0) });
				break;
		}
	});
	const sources = message.sources ?? [];
	if (sources.length) items.push({ kind: 'sources', key: `${message.id}-sources`, sources: sources.map((source) => ({ title: source.title ?? host(source.url), detail: host(source.url), kind: 'web', href: source.url })) });
	if (message.used_memories?.length) items.push({ kind: 'memory_used', key: `${message.id}-used`, facts: message.used_memories.map((memory) => memory.content) });
	if (message.saved_memories?.length && message.sender === 'assistant') items.push({ kind: 'memory_saved', key: `${message.id}-saved`, facts: message.saved_memories.map((memory) => memory.content), ids: message.saved_memories.map((memory) => memory.id) });
	return items;
}

export type MadeImage = Extract<ReplyBlock, { kind: 'image' }>;

/** The images Sora made across a reply's messages (its cards, then the reply), in order. */
export function imagesOf(messages: RenderedMessage[]): MadeImage[] {
	return messages.flatMap((message) => replyBlocks(message, { language: 'en' }).filter((block): block is MadeImage => block.kind === 'image' && block.url !== ''));
}

/** How many images a reply has, in one line: "3 images". What they cost isn't shown. */
export function imagesLine(images: MadeImage[]): string {
	return images.length === 1 ? m.chat_images_meta_one() : m.chat_images_meta({ count: String(images.length) });
}
