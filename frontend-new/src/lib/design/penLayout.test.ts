import { describe, expect, it } from 'vitest';
import exported from './fixtures/exportLayout.json';
import { expandPenComponents, layOutPen, type PenLayoutNode } from './penLayout';

const letters = (_: PenLayoutNode, text: string) => text.length * 8;

function lay(children: object[], screen: object = {}) {
	const doc = { children: [{ type: 'frame', id: 'toko', layout: 'vertical', width: 400, ...screen, children }] };
	return layOutPen(expandPenComponents(doc), { measure: letters });
}

describe('the layout the export uses', () => {
	const expanded = expandPenComponents(exported.pen);
	const laid = layOutPen(expanded, { measure: letters });

	it.each(Object.entries(exported.screens))('puts every element of %s where the exported image has it', (screen, rows) => {
		const seen: unknown[] = [];
		const visit = (node: PenLayoutNode, x: number, y: number) => {
			const box = laid.get(node.id!)!;
			seen.push([node.id!.split('/').at(-1), Math.round(x), Math.round(y), Math.round(box.width), Math.round(box.height)]);
			for (const child of node.children ?? []) visit(child, x + laid.get(child.id!)!.x, y + laid.get(child.id!)!.y);
		};
		visit(expanded.children.find((node) => node.id === screen)!, 0, 0);
		expect(seen).toEqual(rows);
	});
});

describe('components', () => {
	const doc = {
		children: [
			{ type: 'frame', id: 'btn', reusable: true, padding: 12, children: [{ type: 'text', id: 'label', content: 'Bayar', fontSize: 16 }, { type: 'icon', id: 'mark', icon: 'plus' }] },
			{ type: 'frame', id: 'layar', children: [{ type: 'ref', id: 'pay', ref: 'btn', padding: 4, descendants: { label: { content: 'Tunai', fontSize: 12, fontWeight: 600 }, mark: { icon: 'minus' } } }, { type: 'ref', id: 'save', ref: 'btn' }] }
		]
	};
	const expanded = expandPenComponents(doc);
	const [pay, save] = (expanded.children[1].children ?? []) as PenLayoutNode[];

	it('takes every change made to one use of a component', () => {
		expect(pay).toMatchObject({ id: 'pay', type: 'frame', padding: 4 });
		expect(pay.children?.[0]).toMatchObject({ content: 'Tunai', fontSize: 12, fontWeight: 600 });
		expect(pay.children?.[1]).toMatchObject({ icon: 'minus' });
	});

	it('leaves the other uses and the component itself alone', () => {
		expect(save).toMatchObject({ padding: 12 });
		expect(save.children?.[0]).toMatchObject({ content: 'Bayar', fontSize: 16 });
		expect(expanded.children[0].children?.[0]).toMatchObject({ content: 'Bayar', id: 'label' });
		expect(doc.children[1].children?.[0]).toMatchObject({ type: 'ref' });
	});

	it('gives each part of each use its own id', () => {
		expect(pay.children?.map((part) => part.id)).toEqual(['pay/label', 'pay/mark']);
		expect(save.children?.map((part) => part.id)).toEqual(['save/label', 'save/mark']);
	});

	it('remembers which component each use came from', () => {
		expect([...expanded.componentOf]).toEqual([['pay', 'btn'], ['save', 'btn']]);
	});

	it('stops at a component that contains itself', () => {
		const loop = { children: [{ type: 'frame', id: 'a', reusable: true, children: [{ type: 'ref', id: 'again', ref: 'a' }] }] };
		expect(() => expandPenComponents(loop)).not.toThrow();
	});

	it('stays small when a component contains itself twice', () => {
		const twice = { children: [{ type: 'frame', id: 'a', reusable: true, children: [{ type: 'ref', id: 'kiri', ref: 'a' }, { type: 'ref', id: 'kanan', ref: 'a' }] }] };
		expect(expandPenComponents(twice).componentOf.size).toBeLessThan(200);
	});

	it('follows a component made from another component', () => {
		const chained = expandPenComponents({
			children: [
				{ type: 'frame', id: 'dasar', reusable: true, children: [{ type: 'text', id: 'label', content: 'Bayar' }] },
				{ type: 'ref', id: 'utama', ref: 'dasar', reusable: true, fill: '#1B5E43' },
				{ type: 'ref', id: 'pakai', ref: 'utama' }
			]
		});
		expect(chained.children[2]).toMatchObject({ id: 'pakai', type: 'frame', fill: '#1B5E43', children: [{ id: 'pakai/label' }] });
		expect(chained.componentOf.get('pakai')).toBe('utama');
	});

	it('keeps an unknown component as an empty box', () => {
		const lost = expandPenComponents({ children: [{ type: 'ref', id: 'x', ref: 'hilang', width: 40, height: 20 }] });
		expect(lost.children[0]).toMatchObject({ type: 'frame', id: 'x', width: 40 });
	});
});

describe('text', () => {
	const text = (extra: object) => ({ type: 'text', id: 't', content: 'Kopi susu gula aren', fontSize: 16, lineHeight: 1.5, ...extra });

	it('wraps to its width and is as tall as its lines', () => {
		const t = lay([text({ width: 80 })]).get('t')!;
		expect(t.text?.lines).toEqual(['Kopi susu', 'gula aren']);
		expect([t.width, t.height]).toEqual([80, 48]);
	});

	it('uses the line height of the export when none is set', () => {
		expect(lay([text({ lineHeight: undefined })]).get('t')!.height).toBe(22);
	});

	it('cuts to its line limit with an ellipsis', () => {
		const t = lay([text({ width: 72, textGrowth: 'fixed-width', maxLines: 1, textOverflow: 'ellipsis' })]).get('t')!;
		expect(t.text?.lines).toEqual(['Kopi sus…']);
	});

	it('pins the last text of a spread row to the right edge', () => {
		const row = { type: 'frame', id: 'row', width: 'fill_container', justifyContent: 'space-between', children: [{ ...text({}), id: 'name', content: 'Total' }, { ...text({}), id: 'price', content: 'Rp 28.000' }] };
		const laid = lay([row]);
		expect(laid.get('price')!.text?.align).toBe('right');
		expect(laid.get('price')!.x + laid.get('price')!.width).toBe(400);
	});

	it('centres the only label of a centred button', () => {
		const laid = lay([{ type: 'frame', id: 'cta', width: 200, justifyContent: 'center', children: [text({ content: 'Bayar' })] }]);
		expect(laid.get('t')!.text?.align).toBe('center');
	});

	it('leaves a long word whole when nothing limits its lines', () => {
		const t = lay([text({ content: 'Pertanggungjawaban', width: 80, textGrowth: 'fixed-width', textOverflow: 'ellipsis' })]).get('t')!;
		expect(t.text?.lines).toEqual(['Pertanggungjawaban']);
	});

	it('reads the overflow word however it is written', () => {
		expect(lay([text({ width: 72, maxLines: 1, textOverflow: ' Ellipsis ' })]).get('t')!.text?.lines).toEqual(['Kopi sus…']);
	});

	it('takes a line limit of none as one line', () => {
		expect(lay([text({ width: 72, maxLines: 0, textOverflow: 'ellipsis' })]).get('t')!.text?.lines).toHaveLength(1);
	});

	it('breaks lines written on Windows cleanly', () => {
		expect(lay([text({ content: 'Senin\r\nSelasa' })]).get('t')!.text?.lines).toEqual(['Senin', 'Selasa']);
	});

	it('counts letter spacing between letters only', () => {
		expect(lay([text({ content: 'Rp', letterSpacing: 2 })]).get('t')!.width).toBe(18);
	});
});

it('leaves out what is switched off', () => {
	const laid = lay([{ type: 'rectangle', id: 'off', enabled: false, width: 10, height: 10 }, { type: 'rectangle', id: 'on', width: 10, height: 10 }]);
	expect(laid.has('off')).toBe(false);
	expect(laid.get('on')!.y).toBe(0);
});

it('gives an icon its usual size where nothing else decides it', () => {
	const laid = lay([{ type: 'frame', id: 'baris', children: [{ type: 'icon', id: 'ikon', icon: 'plus', width: 'fill_container' }] }]);
	expect(laid.get('ikon')!.width).toBe(20);
});
