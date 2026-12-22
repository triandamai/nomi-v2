import { describe, expect, it, vi } from 'vitest';
import { loadStudioFonts, type FontPage } from './studioFonts';

function page({ stylesheet = 'loads' }: { stylesheet?: 'loads' | 'fails' } = {}) {
	const links = new Map<string, any>();
	const order: string[] = [];
	const fake = {
		getElementById: (id: string) => links.get(id) ?? null,
		createElement: () => {
			const listeners: Record<string, () => void> = {};
			const link: any = {
				dataset: {},
				addEventListener: (type: string, listener: () => void) => (listeners[type] = listener),
				remove: () => links.delete(link.id)
			};
			queueMicrotask(() => {
				order.push(`stylesheet ${stylesheet}`);
				listeners[stylesheet === 'loads' ? 'load' : 'error']?.();
			});
			return link;
		},
		head: { appendChild: (link: any) => links.set(link.id, link) },
		fonts: {
			load: vi.fn(async (face: string) => {
				order.push(face);
				return [];
			})
		}
	};
	return { fake: fake as unknown as FontPage, links, order, load: fake.fonts.load };
}

const FRAUNCES = { families: ['Fraunces'], faces: ['700 16px Fraunces', '400 16px Inter'] };

describe('loadStudioFonts', () => {
	it('waits for the stylesheet and then for each face the design uses', async () => {
		const { fake, links, order } = page();
		expect(await loadStudioFonts(FRAUNCES, fake)).toBe(true);
		expect([...links.values()][0].href).toContain('family=Fraunces');
		expect(order).toEqual(['stylesheet loads', '700 16px Fraunces', '400 16px Inter']);
	});

	it('asks for the stylesheet once and still waits for the faces the next time', async () => {
		const { fake, links, load } = page();
		await loadStudioFonts(FRAUNCES, fake);
		await loadStudioFonts(FRAUNCES, fake);
		expect(links.size).toBe(1);
		expect(load).toHaveBeenCalledTimes(4);
	});

	it('says so when the fonts could not be fetched', async () => {
		const { fake, links } = page({ stylesheet: 'fails' });
		expect(await loadStudioFonts(FRAUNCES, fake)).toBe(false);
		expect(links.size, 'the next design asks again').toBe(0);
	});

	it('has nothing to wait for without web fonts', async () => {
		const { fake, load } = page();
		expect(await loadStudioFonts({ families: [], faces: ['400 16px Georgia'] }, fake)).toBe(false);
		expect(load).not.toHaveBeenCalled();
	});
});
