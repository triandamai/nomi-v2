import { describe, expect, it } from 'vitest';
import { Asking } from './asking.svelte';

const questions = [
	{ title: 'Siapa yang pakai kasirnya?', options: [{ title: 'Aku sendiri', recommended: true }, { title: 'Beberapa kasir' }] },
	{ title: 'Pelanggan bayar pakai apa?', multiple: true, options: [{ title: 'Tunai' }, { title: 'QRIS' }] },
	{ title: 'Apa nama warungnya?', options: [] },
];

describe('Asking', () => {
	it('moves on with one tap, and finishes on the last answer', () => {
		const asking = new Asking([questions[0], questions[0]]);
		expect(asking.pick('Beberapa kasir')).toBe(false);
		expect(asking.step).toBe(1);
		expect(asking.pick('Aku sendiri')).toBe(true);
		expect(asking.answers).toEqual([['Beberapa kasir'], ['Aku sendiri']]);
	});

	it('answers nothing on its own, whatever the crew recommends', () => {
		const asking = new Asking(questions);
		expect(asking.ready).toBe(false);
		expect(asking.next()).toBe(false);
		expect(asking.step).toBe(0);
	});

	it('stays while several answers are ticked, in the order they are offered', () => {
		const asking = new Asking([questions[1]]);
		asking.pick('QRIS');
		asking.pick('Tunai');
		expect(asking.answers).toEqual([['Tunai', 'QRIS']]);
		asking.pick('QRIS');
		expect(asking.answers).toEqual([['Tunai']]);
		expect(asking.next()).toBe(true);
	});

	it('takes a typed answer instead of a pick, or beside ticked ones', () => {
		const asking = new Asking(questions);
		asking.pick('Aku sendiri');
		asking.back();
		asking.typed = 'Aku dan adikku';
		expect(asking.answers[0]).toEqual(['Aku dan adikku']);
		asking.next();
		asking.pick('Tunai');
		asking.typed = ' Kasbon ';
		expect(asking.answers[1]).toEqual(['Tunai', 'Kasbon']);
	});

	it('keeps every answer when going back', () => {
		const asking = new Asking(questions);
		asking.pick('Aku sendiri');
		asking.pick('QRIS');
		asking.next();
		asking.typed = 'Kopi Teduh';
		asking.back();
		asking.back();
		asking.back();
		expect(asking.step).toBe(0);
		expect(asking.picked).toEqual(['Aku sendiri']);
		expect(asking.answers).toEqual([['Aku sendiri'], ['QRIS'], ['Kopi Teduh']]);
	});
});
