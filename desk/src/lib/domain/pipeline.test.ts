import { describe, expect, it } from 'vitest';
import { ACTIVE_POLL_MS, SETTLED_POLL_MS, formatDuration, jobState, pipelineDelay } from './pipeline';
import type { Pipeline, PipelineJob } from './types';

const run = (status: string, conclusion: string | null = null): Pipeline => ({ found: true, runId: 1, status, conclusion, url: 'https://github.com/run/1', jobs: [] });
const job = (status: string, conclusion: string | null = null): PipelineJob => ({ name: 'Deploy', status, conclusion, startedAt: null, completedAt: null, url: 'https://github.com/job/1' });

describe('pipelineDelay', () => {
	it('polls fast before the first answer', () => expect(pipelineDelay(null)).toBe(ACTIVE_POLL_MS));
	it('polls fast while the run is not found', () => expect(pipelineDelay({ found: false })).toBe(ACTIVE_POLL_MS));
	it.each(['queued', 'in_progress', 'waiting', 'requested', 'pending'])('polls fast while %s', (status) => expect(pipelineDelay(run(status))).toBe(ACTIVE_POLL_MS));
	it('polls slowly once completed', () => expect(pipelineDelay(run('completed', 'success'))).toBe(SETTLED_POLL_MS));
});

describe('formatDuration', () => {
	const start = '2026-12-04T07:05:00Z';
	it('is empty before the job starts', () => expect(formatDuration(null, null)).toBe(''));
	it('shows seconds', () => expect(formatDuration(start, '2026-12-04T07:05:45Z')).toBe('45s'));
	it('shows minutes and seconds', () => expect(formatDuration(start, '2026-12-04T07:06:20Z')).toBe('1m 20s'));
	it('shows hours and minutes', () => expect(formatDuration(start, '2026-12-04T08:07:20Z')).toBe('1h 2m'));
	it('counts up to now while running', () => expect(formatDuration(start, null, new Date('2026-12-04T07:05:09Z'))).toBe('9s'));
	it('never goes negative', () => expect(formatDuration(start, '2026-12-04T07:04:00Z')).toBe('0s'));
});

describe('jobState', () => {
	it('queued', () => expect(jobState(job('queued'))).toBe('queued'));
	it('waiting reads as queued', () => expect(jobState(job('waiting'))).toBe('queued'));
	it('in progress', () => expect(jobState(job('in_progress'))).toBe('in progress'));
	it('success', () => expect(jobState(job('completed', 'success'))).toBe('success'));
	it('cancelled', () => expect(jobState(job('completed', 'cancelled'))).toBe('cancelled'));
	it('skipped', () => expect(jobState(job('completed', 'skipped'))).toBe('skipped'));
	it('anything else completed is a failure', () => expect(jobState(job('completed', 'timed_out'))).toBe('failure'));
});
