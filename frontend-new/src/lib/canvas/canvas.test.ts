import { beforeEach, describe, expect, it, vi } from 'vitest';
import { Canvas } from './canvas.svelte';

const said = (key: string, more: Record<string, unknown> = {}) => ({
	type: 'nomi:element-selected',
	key,
	at: { path: 'src/routes/menu/+page.svelte', line: 12, column: 4 },
	tag: 'button',
	kind: 'button',
	name: 'Bayar',
	text: 'Bayar',
	page: '/menu',
	path: '/menu',
	...more,
});

describe('choosing parts for Koda', () => {
	const sent = vi.fn();
	let canvas: Canvas;
	beforeEach(() => {
		sent.mockClear();
		canvas = new Canvas(sent);
		canvas.hear({ type: 'nomi:canvas-ready' });
	});

	it('tells the app which tool is on, again after every page load', () => {
		canvas.use('select');
		canvas.hear({ type: 'nomi:canvas-ready' });
		const modes = sent.mock.calls.map(([message]) => message).filter((message) => message.type === 'nomi:toolbar-mode');
		expect(modes.map((message) => message.mode)).toEqual(['browse', 'select', 'select']);
		expect(modes[0].words.button).toBe('Button');
	});

	it('never turns on a tool this person may not use, not even with a key pressed inside the app', () => {
		canvas = new Canvas(sent, () => ['comment']);
		canvas.hear({ type: 'nomi:canvas-key', key: 's' });
		expect(canvas.mode).toBe('browse');
		canvas.hear({ type: 'nomi:canvas-key', key: 'c' });
		expect(canvas.mode).toBe('comment');
	});

	it('lets more than one part go along, and each can be taken off again', () => {
		canvas.use('select');
		canvas.hear(said('1'));
		canvas.hear(said('2', { kind: 'heading', name: 'Menu', at: { path: 'src/routes/menu/+page.svelte', line: 4, column: 2 } }));
		canvas.hear(said('1'));
		expect(canvas.about.map((part) => part.label)).toEqual(['Button “Bayar”', 'Heading “Menu”']);
		expect(canvas.about[0].text).toBe('About Button “Bayar” on /menu (src/routes/menu/+page.svelte, line 12):');
		canvas.unpick('1');
		expect(canvas.about.map((part) => part.id)).toEqual(['2']);
		expect(sent).toHaveBeenLastCalledWith({ type: 'nomi:canvas-keep', keys: ['2'] });
	});

	it('keeps what was chosen when the tool is put away, and drops it once it is sent', () => {
		canvas.use('select');
		canvas.hear(said('1'));
		canvas.use('browse');
		expect(canvas.about).toHaveLength(1);
		canvas.sent();
		expect(canvas.about).toHaveLength(0);
	});

	it('takes the tool keys pressed inside the app too', () => {
		canvas.hear({ type: 'nomi:canvas-key', key: 's' });
		expect(canvas.mode).toBe('select');
		canvas.hear({ type: 'nomi:canvas-key', key: 'Escape' });
		expect(canvas.mode).toBe('browse');
	});

	it('has no clicking tools when the app never answers', () => {
		vi.useFakeTimers();
		const quiet = new Canvas(sent);
		quiet.loaded();
		expect(quiet.pointing).toBe('waiting');
		vi.advanceTimersByTime(5000);
		expect(quiet.pointing).toBe('none');
		quiet.use('select');
		expect(quiet.mode).toBe('browse');
		quiet.hear({ type: 'nomi:canvas-ready' });
		expect(quiet.pointing).toBe('ready');
		vi.useRealTimers();
	});
});

describe('changing parts by hand', () => {
	const look = { text: 'fixed', one: false, style: true, bySize: true, differs: [], hiddenOn: null, link: false, picture: false, up: 0, down: 0, order: true, fromData: false } as const;
	const sent: Record<string, unknown>[] = [];
	const items = () => sent.filter((message) => message.type === 'nomi:canvas-render').at(-1)?.items as unknown[];
	const open = async () => {
		sent.length = 0;
		const canvas: Canvas = new Canvas(
			(message) => {
				sent.push(message);
				if (message.type === 'nomi:canvas-where') queueMicrotask(() => canvas.hear({ type: 'nomi:where', ask: message.ask, spots: {}, past: {} }));
			},
			() => ['edit', 'select', 'draw', 'comment'],
			{ look: async () => ({ ...look, differs: [] }), theme: async () => null, save: async (_page, edits) => ({ version: 2, before: 1, saved: edits.map((edit) => edit.id), refused: [] }), addPicture: async () => ({ failed: 500 }), pictures: async () => [] },
		);
		canvas.hear({ type: 'nomi:canvas-ready' });
		canvas.use('edit');
		canvas.hear(said('1'));
		await vi.waitFor(() => expect(canvas.edit.look).not.toBeNull());
		canvas.edit.setText('Beli');
		return canvas;
	};

	it('a click opens the part instead of handing it to Koda', async () => {
		const canvas = await open();
		expect(canvas.edit.chosen?.key).toBe('1');
		expect(canvas.about).toHaveLength(0);
		canvas.discuss();
		expect(canvas.mode).toBe('browse');
		expect(canvas.about.map((part) => part.id)).toEqual(['1']);
	});

	it('changes stay on screen and can still be saved after the tool is put away', async () => {
		const canvas = await open();
		canvas.use('browse');
		expect(canvas.edit.count).toBe(1);
		expect(items()).toHaveLength(1);
		canvas.hear({ type: 'nomi:canvas-ready' });
		expect(items()).toHaveLength(1);
		await canvas.edit.save();
		expect(canvas.edit.count).toBe(0);
	});

	it('Escape in the app lets go of the part first, then puts the tool away', async () => {
		const canvas = await open();
		canvas.hear({ type: 'nomi:canvas-key', key: 'Escape' });
		expect(canvas.edit.chosen).toBeNull();
		expect(canvas.mode).toBe('edit');
		canvas.hear({ type: 'nomi:canvas-key', key: 'Escape' });
		expect(canvas.mode).toBe('browse');
	});
});

describe('building together', () => {
	it('tells which part this person has chosen, and shows the others again after every page load', async () => {
		const sent = vi.fn();
		const canvas = new Canvas(sent);
		canvas.hear({ type: 'nomi:canvas-ready' });
		expect(canvas.mine).toBeNull();
		canvas.use('select');
		canvas.hear(said('1', { nth: 1, selector: 'main > button', at: { path: 'src/routes/menu/+page.svelte', line: 12, column: 4, usedAt: [{ path: 'src/routes/+page.svelte', line: 3, column: 0 }] } }));
		expect(canvas.mine).toEqual({ tag: 'button', nth: 1, selector: 'main > button', at: { path: 'src/routes/menu/+page.svelte', line: 12, column: 4 } });
		canvas.use('browse');
		expect(canvas.mine).toBeNull();

		const peers = () => sent.mock.calls.map(([message]) => message).filter((message) => message.type === 'nomi:canvas-peers');
		canvas.showPeers([]);
		expect(peers()).toHaveLength(0);
		const sari = { id: 'u-sari', name: 'Sari', tone: '#0f766e', tag: 'h1', nth: 0, selector: 'h1' };
		canvas.showPeers([sari]);
		canvas.hear({ type: 'nomi:canvas-ready' });
		expect(peers().map((message) => message.peers)).toEqual([[sari], [sari]]);
		canvas.showPeers([]);
		expect(peers().at(-1)?.peers).toEqual([]);
	});
});
