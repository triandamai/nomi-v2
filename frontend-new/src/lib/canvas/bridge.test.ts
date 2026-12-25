import { describe, expect, it } from 'vitest';
import { isReady, readLayers, readPicked, readPlace, readTyped } from './bridge';

const button = {
	type: 'nomi:element-selected',
	key: '4',
	at: { path: 'src/routes/+page.svelte', line: 12, column: 4, usedAt: [] },
	nth: 0,
	repeats: 1,
	tag: 'button',
	kind: 'button',
	name: 'Bayar',
	text: 'Bayar',
	classes: 'px-4',
	looks: { color: 'rgb(0, 0, 0)' },
	outer: true,
	selector: 'main > button',
	path: '/menu',
};

describe('what the app says', () => {
	it('reads a clicked element', () => {
		expect(readPicked(button)).toMatchObject({ key: '4', at: { path: 'src/routes/+page.svelte', line: 12, column: 4 }, kind: 'button', name: 'Bayar', page: '/menu', href: null });
	});

	it('trusts nothing it cannot use: the app is not ours', () => {
		expect(readPicked({ ...button, key: '' })).toBeNull();
		expect(readPicked({ ...button, type: 'something' })).toBeNull();
		expect(readPicked(null)).toBeNull();
		const strange = readPicked({ ...button, kind: 'alarm', name: 'a'.repeat(900), repeats: -3, looks: 'x', at: { path: 7, line: 'x' } });
		expect(strange).toMatchObject({ kind: 'part', repeats: 1, looks: {}, at: null });
		expect(strange!.name).toHaveLength(60);
	});

	it('reads a place in a plain page, and one to look for', () => {
		expect(readPlace({ page: '/', nodes: [1, 0, -4] })).toEqual({ page: '/', nodes: [1, 0, 0] });
		expect(readPlace({ path: 'src/App.vue', find: { tag: 'h1', classes: 'text-2xl', text: 'Kopi' } })).toEqual({ path: 'src/App.vue', find: { tag: 'h1', classes: 'text-2xl', text: 'Kopi' } });
		expect(readPlace('x')).toBeNull();
	});

	it('reads typed text, layers and the first hello', () => {
		expect(readTyped({ type: 'nomi:text-typed', key: '4', from: 'Bayar', to: 'Bayar sekarang' })).toEqual({ key: '4', from: 'Bayar', to: 'Bayar sekarang' });
		expect(readTyped({ type: 'nomi:text-typed', key: '4', from: 'Bayar', to: '' })).toBeNull();
		expect(readLayers({ type: 'nomi:layers', layers: [{ key: '1', kind: 'heading', name: 'Menu', depth: 90, count: 0 }, 'x'], colours: ['rgb(0, 0, 0)', 4] })).toEqual({ layers: [{ key: '1', kind: 'heading', name: 'Menu', depth: 12, count: 1, hidden: false }], colours: ['rgb(0, 0, 0)'] });
		expect(isReady({ type: 'nomi:canvas-ready' })).toBe(true);
	});
});
