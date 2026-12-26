import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { applyBoardEdits, boardColours, readBoardParts, type BoardEdit } from './boardEdits';

type Case = { name: string; edits: BoardEdit[]; expect?: Record<string, unknown>; gone?: string };
const shared = JSON.parse(readFileSync(new URL('../../../../backend/crates/nomi-agent-design/src/board_edits_cases.json', import.meta.url), 'utf8')) as { board: object; cases: Case[] };
const board = JSON.stringify(shared.board);

const at = (value: unknown, pointer: string) =>
	pointer
		.slice(1)
		.split('/')
		.reduce<unknown>((inside, key) => (inside as Record<string, unknown> | undefined)?.[key], value);

describe('changing the board by hand', () => {
	it.each(shared.cases)('changes $name the way it is saved', ({ edits, expect: wanted, gone }) => {
		const changed = applyBoardEdits(board, edits);
		expect(changed.gone).toEqual(gone ? [gone] : []);
		for (const [pointer, value] of Object.entries(wanted ?? {})) expect(at(JSON.parse(changed.json), pointer)).toBe(value);
	});

	it('hands back the very same board when nothing is changed', () => {
		expect(applyBoardEdits(board, []).json).toBe(board);
	});

	it('names each part by the screen it is on and its place in a copied card', () => {
		const parts = readBoardParts(board);
		expect(parts.get('title')).toMatchObject({ screen: 'home', part: 'title', kind: 'text', text: 'Kopi Senja', fill: '$d1-ink', outer: 'home' });
		expect(parts.get('title~2')).toMatchObject({ screen: 'about', part: 'title', text: 'Tentang kami' });
		expect(parts.get('tubruk/order/label')).toMatchObject({ screen: 'home', part: 'tubruk/order/label', kind: 'text', text: 'Tambah', outer: 'tubruk/order' });
		expect(parts.get('tubruk/order')).toMatchObject({ kind: 'shape', text: null, fill: '$d1-accent', outer: 'tubruk' });
		expect(parts.get('home')).toMatchObject({ part: 'home', kind: 'shape', outer: null });
	});

	it('leaves pictures and drawn lines to Sora', () => {
		const parts = readBoardParts(
			JSON.stringify({
				children: [
					{
						id: 'home',
						type: 'frame',
						children: [
							{ id: 'photo', type: 'rectangle', fill: { type: 'image', url: '_images/kopi.png' } },
							{ id: 'mixed', type: 'frame', fill: [{ type: 'color', color: '#111111' }, { type: 'image', url: '_images/kopi.png' }] },
							{ id: 'line', type: 'path', geometry: 'M0 0L10 10' },
							{ id: 'star', type: 'icon_font', iconFontName: 'star', fill: '#B45309' },
							{ id: 'glow', type: 'frame', fill: { type: 'color', color: '#FAF7F2' } },
						],
					},
				],
			}),
		);
		expect(['photo', 'mixed', 'line', 'star', 'glow'].map((id) => parts.get(id)?.kind)).toEqual(['other', 'other', 'other', 'icon', 'shape']);
		expect(parts.get('glow')?.fill).toBe('#FAF7F2');
	});

	it("offers the colours of the design the screen belongs to, and not another design's", () => {
		const two = JSON.stringify({
			variables: {
				'd1-ink': { type: 'color', value: '#1C1917' },
				'd1-accent': { type: 'color', value: '#B45309' },
				'd2-ink': { type: 'color', value: '#09090B' },
				'color-brand': { type: 'color', value: '#2F6F4E' },
				'd1-gap': { type: 'number', value: 16 },
			},
			children: [
				{ id: 'one', type: 'frame', children: [{ id: 'a', type: 'text', content: 'Kopi', fill: '$d1-ink' }] },
				{ id: 'two', type: 'frame', children: [{ id: 'b', type: 'text', content: 'Kopi', fill: '$d2-ink' }] },
			],
		});
		expect(boardColours(two, 'one')).toEqual(['d1-ink', 'd1-accent', 'color-brand']);
		expect(boardColours(two, 'two')).toEqual(['d2-ink', 'color-brand']);
	});

	it('leaves a board that cannot be read as it is', () => {
		expect(applyBoardEdits('{', [{ screen: 'home', part: 'title', text: 'Kopi' }])).toEqual({ json: '{', gone: ['title'] });
		expect(readBoardParts('{').size).toBe(0);
	});
});
