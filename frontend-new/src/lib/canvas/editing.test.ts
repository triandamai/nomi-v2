import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Look, SaveAnswer } from './edits';
import { Editing, type EditingApi } from './editing.svelte';
import type { Theme } from './theme';

const look: Look = { text: 'fixed', one: false, style: true, bySize: true, differs: [], hiddenOn: null, link: false, picture: false, up: 0, down: 3, order: true, fromData: false };
const theme: Theme = {
	path: 'src/routes/layout.css',
	wrap: { light: [':root'], dark: ['.dark'] },
	colours: [{ name: 'primary', light: '#116bb5', dark: '#4c9deb' }, { name: 'primary-foreground', light: '#fafafa', dark: '#0b0d12' }],
	names: { primary: 'primary', 'on-primary': 'primary-foreground' },
	classes: ['primary'],
	channels: [],
	radius: { name: 'radius', value: '0.5rem' },
	fonts: { body: null, heading: null },
};
const place = { path: 'src/routes/menu/+page.svelte', line: 12, column: 4 };
const picked = (key: string, more: Record<string, unknown> = {}) => ({
	type: 'nomi:element-selected', key, at: place, tag: 'button', nth: 0, repeats: 1, kind: 'button', name: 'Bayar', text: 'Bayar', classes: 'text-sm', path: '/menu', order: { index: 0, count: 4 },
	looks: { color: 'rgb(17, 107, 181)', 'background-color': 'rgba(0, 0, 0, 0)', 'font-size': '14px', 'font-weight': '400', 'text-align': 'left', 'border-radius': '8px', 'padding-left': '16px', 'border-top-width': '0px', display: 'inline-flex' },
	...more,
});

describe('changing the app by hand', () => {
	const sent: Record<string, unknown>[] = [];
	const save = vi.fn<EditingApi['save']>();
	const onSaved = vi.fn();
	let editing: Editing;
	const last = (type: string) => sent.filter((message) => message.type === type).at(-1);
	const items = () => last('nomi:canvas-render')?.items as Record<string, unknown>[];
	const choose = async (key = 'k-1', more = {}) => {
		editing.hear(picked(key, more));
		await vi.waitFor(() => expect(editing.look).not.toBeNull());
	};
	const saved = (ids: string[], refused: SaveAnswer['refused'] = []): SaveAnswer => ({ version: 13, before: 12, saved: ids, refused });

	beforeEach(() => {
		sent.length = 0;
		save.mockReset();
		onSaved.mockReset();
		editing = new Editing(
			(message) => {
				sent.push(message);
				if (message.type === 'nomi:canvas-where') queueMicrotask(() => editing.hear({ type: 'nomi:where', ask: message.ask, spots: Object.fromEntries((message.keys as string[]).map((key) => [key, { ...place, line: 14 }])), past: {} }));
			},
			{ look: async () => look, theme: async () => theme, save, addPicture: async () => ({ src: '/images/es-kopi.png' }), pictures: async () => [], saved: onSaved },
		);
		editing.start();
	});

	it('takes back quick typing in one go', async () => {
		await choose();
		editing.setText('Bayar s');
		editing.setText('Bayar sekarang');
		editing.undo();
		expect(editing.count).toBe(0);
		expect(editing.text).toBe('Bayar');
	});

	it('the app changes before anything is saved', async () => {
		await choose();
		editing.setText('Bayar sekarang');
		editing.setStyle('size', 'xl');
		expect(items()).toEqual([
			expect.objectContaining({ key: 'k-1', at: place, tag: 'button', nth: 0, text: 'Bayar sekarang' }),
			expect.objectContaining({ key: 'k-1', css: { 'font-size': '20px', 'line-height': '28px' }, screens: 'all' }),
		]);
		expect(save).not.toHaveBeenCalled();
		expect(editing.count).toBe(2);
	});

	it('three changes are one save', async () => {
		save.mockImplementation(async (_page, edits) => saved(edits.map((edit) => edit.id)));
		await choose();
		editing.setText('Beli');
		editing.setStyle('size', 'xl');
		editing.setStyle('radius', 'full');
		editing.setColour('primary', '#0f766e');
		await editing.save();
		expect(save).toHaveBeenCalledTimes(1);
		const [page, edits] = save.mock.calls[0];
		expect(page).toBe('/menu');
		expect(edits.map(({ at, tag, change }) => ({ at, tag, change }))).toEqual([
			{ at: { ...place, line: 14 }, tag: 'button', change: { kind: 'text', from: 'Bayar', to: 'Beli' } },
			{ at: { ...place, line: 14 }, tag: 'button', change: { kind: 'style', set: { size: 'xl', radius: 'full' }, screens: 'all', shape: { control: true, row: true } } },
			{ at: { path: theme.path, line: 1, column: 0 }, tag: 'theme', change: { kind: 'theme', set: { colours: { primary: { light: '#0f766e', dark: expect.stringMatching(/^#/) } } } } },
		]);
		expect(editing.count).toBe(0);
		expect(last('nomi:canvas-settle')?.ids).toHaveLength(3);
		expect(onSaved).toHaveBeenCalledExactlyOnceWith({ version: 13, before: 12, count: 3 });
	});

	it('Batalkan brings back exactly what was there', async () => {
		await choose();
		editing.setText('Beli');
		editing.setColour('primary', '#0f766e');
		expect(last('nomi:canvas-theme')?.css).toContain('--primary:#0f766e');
		editing.discard();
		expect(items()).toEqual([]);
		expect(last('nomi:canvas-theme')?.css).toBe('');
		expect(editing.count).toBe(0);
	});

	it('goes back one step at a time', async () => {
		await choose();
		editing.setText('Beli');
		editing.setStyle('size', 'xl');
		editing.undo();
		expect(editing.count).toBe(1);
		expect(editing.valueOf('size')).toBe('sm');
		editing.undo();
		expect(editing.count).toBe(0);
		editing.undo();
	});

	it('choosing what it already was is not a change', async () => {
		await choose();
		editing.setStyle('size', 'xl');
		editing.setStyle('size', 'sm');
		editing.setText('Beli');
		editing.setText('Bayar');
		editing.move(1);
		editing.move(-1);
		expect(editing.count).toBe(0);
	});

	it('a colour dragged through many shades is one step back', async () => {
		await choose();
		for (const shade of ['#111111', '#222222', '#333333']) editing.setStyle('color', shade);
		expect(editing.valueOf('color')).toBe('#333333');
		editing.undo();
		expect(editing.count).toBe(0);
	});

	it('a refused edit never loses the others', async () => {
		save.mockImplementation(async (_page, edits) => saved([edits[0].id], [{ id: edits[1].id, why: 'changed' }]));
		await choose();
		editing.setText('Beli');
		editing.setStyle('size', 'xl');
		await editing.save();
		expect(editing.count).toBe(1);
		expect(editing.refused).toEqual([expect.objectContaining({ why: 'changed', part: "Button “Bayar”" })]);
		editing.drop(editing.refused[0].id);
		expect(editing.count).toBe(0);
		expect(editing.refused).toEqual([]);
	});

	it('keeps every change when saving does not work', async () => {
		save.mockResolvedValue({ failed: 503 });
		await choose();
		editing.setText('Beli');
		await editing.save();
		expect(editing.count).toBe(1);
		expect(editing.problem).toBe(503);
		expect(editing.saving).toBe(false);
	});

	it('what is typed while saving is kept for the next save', async () => {
		let finish = (_: SaveAnswer) => {};
		save.mockImplementationOnce((_page, edits) => new Promise((resolve) => (finish = () => resolve(saved(edits.map((edit) => edit.id))))));
		await choose();
		editing.setText('Beli');
		const saving = editing.save();
		await vi.waitFor(() => expect(save).toHaveBeenCalled());
		editing.setText('Beli dua');
		finish(saved([]));
		await saving;
		save.mockImplementation(async (_page, edits) => saved(edits.map((edit) => edit.id)));
		await editing.save();
		expect(save.mock.calls[1][1][0].change).toEqual({ kind: 'text', from: 'Beli', to: 'Beli dua' });
	});

	it('shows everything again after the app was loaded anew', async () => {
		await choose();
		editing.setText('Beli');
		sent.length = 0;
		editing.ready();
		expect(items()).toEqual([expect.objectContaining({ text: 'Beli' })]);
		expect(last('nomi:canvas-keep')).toMatchObject({ keys: ['k-1'], parts: [{ key: 'k-1', at: place, tag: 'button', nth: 0 }] });
	});

	it('text that comes from data is not opened for typing', async () => {
		editing = new Editing((message) => void sent.push(message), { look: async () => ({ ...look, text: 'data', fromData: true }), theme: async () => null, save, addPicture: async () => ({ failed: 500 }), pictures: async () => [] });
		editing.start();
		await choose();
		editing.hear({ type: 'nomi:text-asked', key: 'k-1' });
		await Promise.resolve();
		expect(last('nomi:canvas-type')).toBeUndefined();
		editing.setText('x');
		expect(editing.count).toBe(0);
	});

	it('it works with only a keyboard', async () => {
		await choose();
		editing.setText('Beli');
		expect(editing.press({ key: 'z', command: true, shift: false })).toBe(true);
		expect(editing.count).toBe(0);
		expect(editing.press({ key: 'Escape', command: false, shift: false })).toBe(true);
		expect(editing.chosen).toBeNull();
		expect(editing.press({ key: 'Escape', command: false, shift: false })).toBe(false);
	});

	it('a new picture shows as soon as it is in the app', async () => {
		editing = new Editing((message) => void sent.push(message), { look: async () => ({ ...look, picture: true }), theme: async () => null, save, addPicture: async () => ({ src: '/images/es-kopi.png' }), pictures: async () => [] });
		await choose('k-1', { tag: 'img', kind: 'image', src: '/images/kopi.png' });
		expect(await editing.addPicture(new File(['x'], 'es kopi.png', { type: 'image/png' }))).toBeNull();
		expect(editing.picture).toBe('/images/es-kopi.png');
		expect(items()).toEqual([expect.objectContaining({ values: { src: '/images/es-kopi.png', srcset: null } })]);
	});

	it('a picture that takes a while still lands on the part it was asked for', async () => {
		let arrive = (_: { src: string }) => {};
		const asked: unknown[] = [];
		const makePicture = (wish: unknown) => (asked.push(wish), new Promise<{ src: string }>((resolve) => (arrive = resolve)));
		editing = new Editing((message) => void sent.push(message), { look: async () => ({ ...look, picture: true }), theme: async () => null, save, addPicture: async () => ({ src: '' }), pictures: async () => [], makePicture });
		await choose('k-1', { tag: 'img', kind: 'image', src: '/images/kopi.png' });
		const making = editing.makePicture('Es kopi di meja kayu', false);
		expect(editing.making).toBe('k-1');
		editing.hear(picked('k-2', { tag: 'img', kind: 'image', src: '/images/teh.png' }));
		arrive({ src: '/images/es-kopi-di-meja-kayu.jpg' });
		expect(await making).toBeNull();
		expect(asked).toEqual([{ shows: 'Es kopi di meja kayu', like: '/images/kopi.png', change: false }]);
		expect(items()).toEqual([expect.objectContaining({ key: 'k-1', values: { src: '/images/es-kopi-di-meja-kayu.jpg', srcset: null, alt: 'Es kopi di meja kayu' } })]);
		expect(editing.making).toBeNull();
	});

	it('what to change about a picture is not what it shows', async () => {
		editing = new Editing((message) => void sent.push(message), { look: async () => ({ ...look, picture: true }), theme: async () => null, save, addPicture: async () => ({ src: '' }), pictures: async () => [], makePicture: async () => ({ src: '/images/lebih-terang.jpg' }) });
		await choose('k-1', { tag: 'img', kind: 'image', src: '/images/kopi.png' });
		await editing.makePicture('Lebih terang', true);
		expect(items()).toEqual([expect.objectContaining({ values: { src: '/images/lebih-terang.jpg', srcset: null } })]);
	});

	it('removing, copying and dragging are changes too', async () => {
		await choose();
		editing.hear({ type: 'nomi:dragged', key: 'k-1', steps: 2 });
		expect(items()).toEqual([expect.objectContaining({ key: 'k-1', move: 2 })]);
		editing.copy();
		expect(items()[1]).toMatchObject({ copy: true });
		editing.remove();
		expect(items()).toEqual([expect.objectContaining({ key: 'k-1', hidden: true })]);
		expect(editing.chosen).toBeNull();
	});

	it('only on phones, and the same everywhere again', async () => {
		await choose();
		editing.setStyle('size', 'xl');
		editing.screens = 'phone';
		editing.setStyle('size', 'xs');
		expect(items().map((item) => item.screens)).toEqual(['all', 'phone']);
		expect(editing.differs).toEqual(['size']);
		editing.sameEverywhere('size');
		expect(items()).toEqual([expect.objectContaining({ screens: 'all', css: expect.objectContaining({ 'font-size': '12px' }) })]);
		expect(editing.differs).toEqual([]);
	});
});
