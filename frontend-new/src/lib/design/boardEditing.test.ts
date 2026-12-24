import { describe, expect, it, vi } from 'vitest';
import { BoardEditing } from './boardEditing.svelte';

const BOARD = JSON.stringify({
	variables: { 'd1-ink': { type: 'color', value: '#1C1917' }, 'd1-accent': { type: 'color', value: '#B45309' } },
	children: [
		{
			id: 'home',
			type: 'frame',
			children: [
				{ id: 'title', type: 'text', content: 'Kopi Senja', fill: '$d1-ink' },
				{ id: 'buy', type: 'frame', fill: '$d1-accent', children: [{ id: 'label', type: 'text', content: 'Pesan', fill: '#FFFFFF' }] },
			],
		},
	],
});
const words = (editing: BoardEditing) => JSON.parse(editing.json).children[0].children[0].content as string;

function opened(id = 'title') {
	const editing = new BoardEditing('s1', 3);
	editing.show(BOARD, true);
	editing.choose(id);
	return editing;
}
const answers = (body: object, status = 201) => vi.fn(async () => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } }));

describe('changing the board by hand', () => {
	it('shows a change on the board at once and counts each part once', () => {
		const editing = opened();
		expect(editing.json).toBe(BOARD);
		editing.setText('Kopi');
		editing.setText('Kopi Senja Dago');
		expect(words(editing)).toBe('Kopi Senja Dago');
		expect(editing.count).toBe(1);
		editing.setFill('$d1-accent');
		expect(editing.count).toBe(2);
		expect(editing.part).toMatchObject({ text: 'Kopi Senja Dago', fill: '$d1-accent' });
	});

	it('is back to no change when the words are typed back', () => {
		const editing = opened();
		editing.setText('Kopi');
		editing.setText('Kopi Senja');
		expect(editing.count).toBe(0);
		expect(editing.json).toBe(BOARD);
	});

	it('undoes one change at a time, and typing is one change', () => {
		vi.useFakeTimers();
		const editing = opened();
		editing.setText('Kopi');
		vi.advanceTimersByTime(200);
		editing.setText('Kopi D');
		vi.advanceTimersByTime(5000);
		editing.setText('Kopi Dago');
		editing.undo();
		expect(words(editing)).toBe('Kopi D');
		editing.undo();
		expect(editing.count).toBe(0);
		editing.undo();
		expect(words(editing)).toBe('Kopi Senja');
		vi.useRealTimers();
	});

	it('steps out from a label to the button around it, up to the screen', () => {
		const editing = opened('label');
		editing.chooseOuter();
		expect(editing.part).toMatchObject({ id: 'buy', kind: 'shape' });
		editing.chooseOuter();
		expect(editing.part?.id).toBe('home');
		editing.chooseOuter();
		expect(editing.part?.id).toBe('home');
	});

	it('forgets a part that is not on the board', () => {
		expect(opened('gone').part).toBeNull();
	});

	it('saves everything as one version', async () => {
		const editing = opened();
		editing.setText('Kopi Dago');
		editing.choose('buy');
		editing.setFill('#2F6F4E');
		const fetchFn = answers({ version: 4 });
		expect(await editing.save(3, fetchFn)).toBe(4);
		expect(fetchFn).toHaveBeenCalledTimes(1);
		const [url, sent] = fetchFn.mock.calls[0] as unknown as [string, RequestInit];
		expect(url).toBe('/chat/s1/api/design/edit');
		expect(JSON.parse(sent.body as string)).toEqual({
			version: 3,
			edits: [
				{ screen: 'home', part: 'title', text: 'Kopi Dago' },
				{ screen: 'home', part: 'buy', fill: '#2F6F4E' },
			],
		});
		expect(editing.count).toBe(0);
		expect(words(editing)).toBe('Kopi Dago');
	});

	it("puts the changes on Sora's newer version when she saved one meanwhile", async () => {
		const editing = opened();
		editing.setText('Kopi Dago');
		const fetchFn = answers({ version: 6 });
		await editing.save(5, fetchFn);
		expect(JSON.parse((fetchFn.mock.calls[0] as unknown as [string, RequestInit])[1].body as string).version).toBe(5);
	});

	it('builds the next change on what it just saved, even before the board has caught up', async () => {
		const editing = opened();
		editing.setText('Kopi Dago');
		await editing.save(3, answers({ version: 4 }));
		editing.choose('title');
		editing.setText('Kopi Lembang');
		const fetchFn = answers({ version: 5 });
		await editing.save(3, fetchFn);
		expect(JSON.parse((fetchFn.mock.calls[0] as unknown as [string, RequestInit])[1].body as string).version).toBe(4);
	});

	it('stays on an older version the person opened to change it', async () => {
		const editing = new BoardEditing('s1', 2);
		editing.show(BOARD, false);
		editing.choose('title');
		editing.setText('Kopi Dago');
		const fetchFn = answers({ version: 6 });
		await editing.save(5, fetchFn);
		expect(JSON.parse((fetchFn.mock.calls[0] as unknown as [string, RequestInit])[1].body as string).version).toBe(2);
	});

	it('keeps the changes and says why when they could not be saved', async () => {
		const editing = opened();
		editing.setText('Kopi Dago');
		expect(await editing.save(3, answers({ message: 'gone' }, 409))).toBeNull();
		expect([editing.problem, editing.count]).toEqual([409, 1]);
		expect(await editing.save(3, vi.fn(async () => Promise.reject(new TypeError('offline'))))).toBeNull();
		expect([editing.problem, editing.saving]).toEqual([0, false]);
		editing.discard();
		expect([editing.problem, editing.count]).toEqual([null, 0]);
	});
});
