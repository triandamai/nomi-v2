import { describe, expect, it } from 'vitest';
import { meaningfulWords, resolveTaskCard, type MatchCard } from './task-match';

const card = (id: number, key: string, title: string, extra: Partial<MatchCard> = {}): MatchCard => ({
	id,
	key,
	title,
	status: 'todo',
	type: 'task',
	assigneeId: null,
	...extra,
});

describe('meaningfulWords', () => {
	it('drops labels, stop words, generic verbs and plural s', () => {
		expect(meaningfulWords('[DEV] Add retry buttons to the checkout page')).toEqual(['retry', 'button', 'checkout', 'page']);
	});
	it('drops Indonesian stop words and verbs', () => {
		expect(meaningfulWords('Tambah tombol bayar untuk halaman checkout')).toEqual(['tombol', 'bayar', 'halaman', 'checkout']);
	});
	it('reads branch slugs', () => {
		expect(meaningfulWords('feat/checkout-retry-button')).toEqual(['checkout', 'retry', 'button']);
	});
});

describe('resolveTaskCard', () => {
	const cards = [
		card(1, 'KAN-12', 'Checkout: retry button for failed payments'),
		card(2, 'KAN-13', 'Invoice PDF export'),
		card(3, 'KAN-14', 'Onboarding checklist copy'),
	];

	it('claims the card named by an explicit key', () => {
		expect(resolveTaskCard({ issueKey: 'kan-13', title: 'anything', cards, callerMemberId: 7 })).toMatchObject({ kind: 'claim', reason: 'key', card: { key: 'KAN-13' } });
	});

	it('claims the card whose key is in the branch', () => {
		expect(resolveTaskCard({ title: 'Something else', branch: 'feat/kan-14-copy', cards, callerMemberId: 7 })).toMatchObject({ kind: 'claim', reason: 'branch', card: { key: 'KAN-14' } });
	});

	it('claims the card whose key is in the title', () => {
		expect(resolveTaskCard({ title: 'Finish KAN-12 today', cards, callerMemberId: 7 })).toMatchObject({ kind: 'claim', reason: 'key', card: { key: 'KAN-12' } });
	});

	it('claims one clear title match', () => {
		expect(resolveTaskCard({ title: 'Add a retry button when checkout payments fail', cards, callerMemberId: 7 })).toMatchObject({ kind: 'claim', reason: 'title', card: { key: 'KAN-12' } });
	});

	it('claims a clear match already assigned to the caller', () => {
		const mine = [card(1, 'KAN-12', 'Checkout retry button', { assigneeId: 7 })];
		expect(resolveTaskCard({ title: 'checkout retry button', cards: mine, callerMemberId: 7 })).toMatchObject({ kind: 'claim', reason: 'title' });
	});

	it('never auto-claims a card that belongs to someone else', () => {
		const theirs = [card(1, 'KAN-12', 'Checkout retry button', { assigneeId: 9 })];
		const r = resolveTaskCard({ title: 'checkout retry button', cards: theirs, callerMemberId: 7 });
		expect(r.kind).toBe('choose');
		if (r.kind === 'choose') expect(r.candidates.map((c) => c.key)).toEqual(['KAN-12']);
	});

	it('asks instead of guessing when two cards match about equally', () => {
		const twins = [card(1, 'KAN-20', 'Checkout retry button'), card(2, 'KAN-21', 'Checkout retry banner')];
		const r = resolveTaskCard({ title: 'checkout retry', cards: twins, callerMemberId: 7 });
		expect(r.kind).toBe('choose');
		if (r.kind === 'choose') expect(r.candidates.map((c) => c.key).sort()).toEqual(['KAN-20', 'KAN-21']);
	});

	it('asks when a match is close but not clear', () => {
		const r = resolveTaskCard({ title: 'Invoice email reminders', cards: [card(2, 'KAN-13', 'Invoice email PDF export layout')], callerMemberId: 7 });
		expect(r.kind).toBe('choose');
	});

	it('creates when nothing is close', () => {
		expect(resolveTaskCard({ title: 'Dark mode for the wiki sidebar', cards, callerMemberId: 7 })).toEqual({ kind: 'create' });
	});

	it('creates when asked to, whatever matches', () => {
		expect(resolveTaskCard({ title: 'checkout retry button', createNew: true, cards, callerMemberId: 7 })).toEqual({ kind: 'create' });
	});

	it('ignores done cards and epics', () => {
		const closed = [card(1, 'KAN-12', 'Checkout retry button', { status: 'done' }), card(2, 'KAN-30', 'Checkout retry button epic', { type: 'epic' })];
		expect(resolveTaskCard({ title: 'checkout retry button', cards: closed, callerMemberId: 7 })).toEqual({ kind: 'create' });
	});

	it('one shared word is never enough', () => {
		expect(resolveTaskCard({ title: 'Checkout analytics', cards, callerMemberId: 7 })).toEqual({ kind: 'create' });
	});

	it('reports an unknown explicit key as missing', () => {
		expect(resolveTaskCard({ issueKey: 'KAN-999', title: 'x', cards, callerMemberId: 7 })).toEqual({ kind: 'missing', key: 'KAN-999' });
	});
});
