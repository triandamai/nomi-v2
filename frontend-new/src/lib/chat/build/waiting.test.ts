import { describe, expect, it } from 'vitest';
import type { QueuedAsk } from '$lib/projects/asks';
import { closestPlace, follow } from './waiting';

const ask = (message: string, state: QueuedAsk['state'], when: 'next' | 'after' = 'next'): QueuedAsk => ({ id: `job-${message}`, text: message, who: 'Budi', mine: true, state, created_at: '2026-12-21T07:00:00Z', message_id: message, when });
const line = (...asks: QueuedAsk[]) => ({ asks, ahead: null });

describe('a message sent while Koda works', () => {
	it('waits for his next step, or until this work is done', () => {
		expect(follow({}, line(ask('m1', 'running'), ask('m2', 'next'), ask('m3', 'queued', 'after')))).toEqual({ m2: 'next', m3: 'after' });
	});

	it('is taken once it is out of the line and he still works', () => {
		const before = follow({}, line(ask('m1', 'running'), ask('m2', 'next'), ask('m3', 'queued', 'after')));
		expect(follow(before, line(ask('m1', 'running'), ask('m3', 'queued', 'after')))).toEqual({ m2: 'taken', m3: 'after' });
	});

	it('says nothing more once it has a turn of its own', () => {
		const before = follow({}, line(ask('m1', 'running'), ask('m2', 'next')));
		expect(follow(before, line(ask('m2', 'running')))).toEqual({});
	});

	it('is not waiting for Koda when nobody works on this app yet', () => {
		expect(follow({}, { asks: [ask('m1', 'next')], ahead: 2 })).toEqual({});
	});

	it('is forgotten when he is done', () => {
		expect(follow({ m2: 'taken' }, line())).toEqual({});
	});
});

describe('the place in line', () => {
	it('starts where the person is, and only goes down until it’s their turn', () => {
		const seen = [2, 5, 1, 0, 4].reduce<(number | null)[]>((places, ahead) => [...places, closestPlace(places.at(-1) ?? null, ahead)], []);
		expect(seen).toEqual([3, 3, 2, 1, 1]);
		expect(closestPlace(1, null)).toBeNull();
	});
});
