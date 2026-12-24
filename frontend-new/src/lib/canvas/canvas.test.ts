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
