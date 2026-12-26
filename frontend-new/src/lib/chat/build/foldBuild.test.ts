import { describe, expect, it } from 'vitest';
import type { RenderedMessage } from '$lib/adapters/api';
import { threadEntries, withLiveWork, type ThreadEntry } from '../thread';
import { buildTook, openList } from './foldBuild';

let clock = 0;
function msg(partial: Partial<RenderedMessage>): RenderedMessage {
	clock += 1;
	return {
		id: `m${clock}`,
		sender: 'assistant',
		content: '',
		content_html: '',
		content_blocks: null,
		created_at: new Date(Date.UTC(2026, 11, 21, 7, 0, clock)).toISOString(),
		my_feedback: null,
		agent_display_name: 'Koda',
		memory_count: 0,
		...partial,
	} as RenderedMessage;
}
const blocks = (...all: Record<string, unknown>[]) => ({ content_blocks: all as never });
const asked = (content = 'Buat kasir') => msg({ sender: 'user', content, agent_display_name: null });
const list = () => msg({ content: 'To-do', ...blocks({ kind: 'todo_list', items: [{ id: '1', text: 'Menu', status: 'done', path: '/menu' }] }) });
const wrote = (path: string) => msg({ content: `Wrote ${path}`, ...blocks({ kind: 'file_write', path, content: 'a', previous_content: null }) });
const question = () => msg({ content: 'Bayar pakai apa?', ...blocks({ kind: 'questions', blocking: false, questions: [{ id: 'q1', question: 'Bayar pakai apa?', options: [{ label: 'Tunai' }, { label: 'QRIS' }] }] }) });
const ready = () => msg({ content: 'Siap', ...blocks({ kind: 'build_ready', version: 2, first: true, pages: [{ name: 'Menu', path: '/menu' }], left_out: [], problems: [] }) });
const said = (content = 'Aku pilih tunai dan QRIS.', name = 'Koda') => msg({ content, agent_display_name: name });

const entries = (...messages: RenderedMessage[]) => threadEntries(messages, { locale: 'id', now: new Date('2026-12-21T08:00:00Z'), timeZone: 'UTC', newFromId: null, build: true });
const replies = (all: ThreadEntry[]) => all.filter((entry): entry is Extract<ThreadEntry, { type: 'reply' }> => entry.type === 'reply');

describe('one build in the chat', () => {
	it('keeps the list, the question, the ready card and what he says as one reply, in that order', () => {
		const [todo, asks, done, text] = [list(), question(), ready(), said()];
		const shown = replies(entries(asked(), todo, asks, done, text));
		expect(shown).toHaveLength(1);
		expect(shown[0].message).toBe(text);
		expect(shown[0].lead).toEqual([todo, asks, done]);
		expect([shown[0].bare, shown[0].quiet]).toEqual([false, false]);
	});

	it('stays the same reply from the first card to the last word', () => {
		const [user, todo, asks, text] = [asked(), list(), question(), said()];
		const keys = [[user, todo], [user, todo, asks], [user, todo, asks, text]].map((messages) => replies(entries(...messages))[0].key);
		expect(new Set(keys).size).toBe(1);
		expect(replies(entries(user, todo))[0].bare).toBe(true);
	});

	it('takes along every step he took, whichever message they came with', () => {
		const shown = replies(entries(asked(), wrote('a.svelte'), list(), wrote('b.svelte'), question(), wrote('c.svelte'), said()));
		expect(shown).toHaveLength(1);
		expect(shown[0].activities.map((step) => step.target)).toEqual(['a.svelte', 'b.svelte', 'c.svelte']);
	});

	it('hands the steps so far to the live reply while he works', () => {
		const { shown, saved } = withLiveWork(entries(asked(), wrote('a.svelte'), list(), wrote('b.svelte')), ['Koda']);
		expect(replies(shown)).toHaveLength(1);
		expect(replies(shown)[0].activities).toEqual([]);
		expect(saved.Koda.activities.map((step) => step.target)).toEqual(['a.svelte', 'b.svelte']);
	});

	it('keeps two people’s replies apart, and two turns', () => {
		expect(replies(entries(asked(), list(), said('Aku lihat dulu', 'Rena')))).toHaveLength(2);
		expect(replies(entries(asked(), list(), asked('Tambah logo'), said()))).toHaveLength(2);
	});

	it('counts the time from the question to his last word, also with a message in between', () => {
		const at = (seconds: number) => ({ created_at: new Date(Date.UTC(2026, 11, 21, 7, 30, seconds)).toISOString() });
		const [first, todo, more, text] = [{ ...asked(), ...at(0) }, { ...list(), ...at(5) }, { ...asked('Tambah logo'), ...at(20) }, { ...said(), ...at(200) }];
		expect(buildTook(entries(first, todo, text), 2)).toBe(200_000);
		expect(buildTook(entries(first, todo, more, text), 2)).toBe(200_000);
		expect(buildTook(entries(first, todo), 2)).toBe(5_000);
	});

	it('keeps the list open until his last word, also when you write in between', () => {
		const [first, todo, more, text] = [asked(), list(), asked('Tambah logo'), said()];
		expect(openList(entries(first, todo))).toBe(todo.id);
		expect(openList(entries(first, todo, more))).toBe(todo.id);
		expect(openList(entries(first, todo, more, text))).toBeNull();
		expect(openList(entries(first, todo, text, more)), 'a small change after a finished build').toBeNull();
	});

	it('leaves a chat outside a build as it was', () => {
		const shown = replies(threadEntries([asked(), list(), said()], { locale: 'id', now: new Date('2026-12-21T08:00:00Z'), timeZone: 'UTC', newFromId: null }));
		expect(shown.map((entry) => entry.lead)).toEqual([[], []]);
	});
});
