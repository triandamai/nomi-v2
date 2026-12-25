import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { advance, steadyText } from './steadyText.svelte';

const burst = 'Koda menulis halaman menu, keranjang, dan laporan harian untuk warung kopi. '.repeat(6).trim();

function follow(first = '') {
	let text = $state(first);
	let ended = $state(false);
	let steady!: ReturnType<typeof steadyText>;
	const stop = $effect.root(() => {
		steady = steadyText(() => text, () => ended);
	});
	flushSync();
	return {
		get shown() {
			return steady.shown;
		},
		write(next: string) {
			text = next;
			flushSync();
		},
		end() {
			ended = true;
			flushSync();
		},
		stop,
	};
}

let stop: (() => void) | undefined;
afterEach(() => {
	stop?.();
	stop = undefined;
	vi.restoreAllMocks();
});

describe('advance', () => {
	it('lets a word out at a time, more when it is far behind', () => {
		expect(advance('', 'Menu sudah jadi')).toBe('Menu ');
		expect(advance('Menu ', 'Menu sudah jadi')).toBe('Menu sudah ');
		expect(advance('', burst).length).toBeGreaterThan(30);
	});

	it('gets through a long word without spaces', () => {
		expect(advance('', 'x'.repeat(400)).length).toBeGreaterThan(10);
		expect(advance('', 'x'.repeat(400)).length).toBeLessThan(200);
	});

	it('starts over when the text is another one', () => {
		expect(advance('Menu sudah', 'Lanjut keranjang')).toBe('Lanjut ');
	});

	it('never cuts a character in half', () => {
		let shown = '';
		const smiles = '😀'.repeat(60);
		while (shown !== smiles) {
			shown = advance(shown, smiles);
			expect(shown.isWellFormed()).toBe(true);
		}
	});
});

describe('steadyText', () => {
	it('lets a burst out over several frames and gets all of it out', async () => {
		const reply = follow();
		stop = reply.stop;
		reply.write(burst);
		expect(reply.shown).not.toBe(burst);
		const seen = new Set<string>();
		await vi.waitFor(
			() => {
				seen.add(reply.shown);
				expect(reply.shown).toBe(burst);
			},
			{ timeout: 3000, interval: 10 },
		);
		expect(seen.size).toBeGreaterThan(4);
	});

	it('shows what was already there at once', () => {
		const reply = follow(burst);
		stop = reply.stop;
		expect(reply.shown).toBe(burst);
	});

	it('shows everything at once when the reply is over', () => {
		const reply = follow();
		stop = reply.stop;
		reply.write(burst);
		reply.end();
		expect(reply.shown).toBe(burst);
	});

	it('shows it at once for someone who asked for less motion', () => {
		vi.spyOn(window, 'matchMedia').mockReturnValue({ matches: true } as MediaQueryList);
		const reply = follow();
		stop = reply.stop;
		reply.write(burst);
		expect(reply.shown).toBe(burst);
	});

	it('is empty as soon as the text is gone', () => {
		const reply = follow(burst);
		stop = reply.stop;
		reply.write('');
		expect(reply.shown).toBe('');
	});
});
