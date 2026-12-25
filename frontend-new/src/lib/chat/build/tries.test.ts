import { describe, expect, it } from 'vitest';
import type { RenderedMessage } from '$lib/adapters/api';
import { needsPeople } from './tries';

const reply = (...content_blocks: Record<string, unknown>[]) => ({ sender: 'agent', content_blocks }) as unknown as RenderedMessage;
const ask = { sender: 'user', content_blocks: [] } as unknown as RenderedMessage;
const stopped = reply({ kind: 'run_failed' });
const broken = reply({ kind: 'build_ready', version: 1, problems: ['Checkout does not open'] });
const works = reply({ kind: 'build_ready', version: 1, problems: [] });

describe('needsPeople', () => {
	it('is after three failed tries in a row, whatever was said in between', () => {
		expect(needsPeople([ask, stopped, ask, broken])).toBe(false);
		expect(needsPeople([ask, stopped, ask, broken, ask, reply(), stopped])).toBe(true);
	});

	it('starts counting again after one that worked', () => {
		expect(needsPeople([stopped, stopped, works, stopped])).toBe(false);
		expect(needsPeople([])).toBe(false);
	});
});
