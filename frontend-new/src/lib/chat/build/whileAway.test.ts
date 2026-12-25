import { describe, expect, it } from 'vitest';
import type { RenderedMessage } from '$lib/adapters/api';
import { awayLine } from './whileAway';

const LEFT = '2026-12-25T08:00:00Z';
const said = (hour: number, sender: 'user' | 'agent', ...content_blocks: Record<string, unknown>[]) =>
	({ id: `m${hour}`, sender, content: 'x', content_blocks, created_at: `2026-12-25T${String(hour).padStart(2, '0')}:00:00Z` }) as unknown as RenderedMessage;
const ready = (over: Record<string, unknown> = {}) => ({ kind: 'build_ready', version: 2, first: false, pages: [], left_out: [], problems: [], ...over });

describe('awayLine', () => {
	it('nothing happened means no line', () => {
		expect(awayLine([said(6, 'user'), said(7, 'agent', ready())], LEFT)).toBeNull();
		expect(awayLine([], LEFT)).toBeNull();
		expect(awayLine([said(9, 'agent', ready())], null)).toBeNull();
		expect(awayLine([said(9, 'user'), said(10, 'agent')], LEFT)).toBeNull();
	});

	it('says what Koda finished since, and that the newest version is open', () => {
		expect(awayLine([said(7, 'user'), said(9, 'agent', ready({ first: true, version: 1 }))], LEFT)).toBe('While you were away, your app got its first version. It is open now.');
		expect(awayLine([said(6, 'agent', ready()), said(9, 'agent', ready())], LEFT)).toBe('While you were away, Koda finished one change. The newest version is open.');
		expect(awayLine([said(9, 'agent', ready()), said(10, 'user'), said(11, 'agent', ready())], LEFT)).toBe('While you were away, Koda finished 2 changes. The newest version is open.');
	});

	it('is honest when the last thing did not work out', () => {
		expect(awayLine([said(9, 'agent', ready()), said(10, 'agent', ready({ problems: ['Checkout does not open'] }))], LEFT)).toBe('While you were away, Koda worked on it, but not everything runs yet.');
		expect(awayLine([said(9, 'agent', ready()), said(10, 'agent', { kind: 'run_failed' })], LEFT)).toBe('While you were away, Koda stopped before it was done.');
	});

	it('says when a question waits, unless someone already answered it', () => {
		const asks = said(9, 'agent', { kind: 'questions', questions: [] });
		expect(awayLine([asks], LEFT)).toBe('While you were away, Koda stopped to ask you something.');
		expect(awayLine([asks, said(10, 'user')], LEFT)).toBeNull();
		expect(awayLine([said(9, 'agent', { kind: 'questions', blocking: false, questions: [] })], LEFT)).toBeNull();
	});
});
