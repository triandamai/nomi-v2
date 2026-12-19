import { describe, expect, it } from 'vitest';
import { ACTIVE_POLL_MS, SETTLED_POLL_MS, formatDuration, jobState, nextPipelinePollMs, pipelineDelay, runPill } from './pipeline';
import type { Pipeline, PipelineJob } from './types';

const run = (status: string, conclusion: string | null = null): Pipeline => ({ found: true, runId: 1, status, conclusion, url: 'https://github.com/run/1', jobs: [] });
const job = (status: string, conclusion: string | null = null): PipelineJob => ({ name: 'Deploy', status, conclusion, startedAt: null, completedAt: null, url: 'https://github.com/job/1' });

describe('pipelineDelay', () => {
	it('polls fast before the first answer', () => expect(pipelineDelay(null)).toBe(ACTIVE_POLL_MS));
	it('polls fast while the run is not found', () => expect(pipelineDelay({ found: false })).toBe(ACTIVE_POLL_MS));
	it.each(['queued', 'in_progress', 'waiting', 'requested', 'pending'])('polls fast while %s', (status) => expect(pipelineDelay(run(status))).toBe(ACTIVE_POLL_MS));
	it('polls slowly once completed', () => expect(pipelineDelay(run('completed', 'success'))).toBe(SETTLED_POLL_MS));
});

describe('nextPipelinePollMs', () => {
	it('polls fast before the first answer or while not found', () => {
		expect(nextPipelinePollMs(null)).toBe(ACTIVE_POLL_MS);
		expect(nextPipelinePollMs({ found: false })).toBe(ACTIVE_POLL_MS);
	});
	it.each(['queued', 'in_progress', 'waiting', 'requested', 'pending'])('polls fast while %s', (status) => {
		expect(nextPipelinePollMs(run(status))).toBe(ACTIVE_POLL_MS);
	});
	it('stops polling once completed', () => {
		expect(nextPipelinePollMs(run('completed', 'success'))).toBeNull();
		expect(nextPipelinePollMs(run('completed', 'failure'))).toBeNull();
	});
	it('stops polling on errors or rate limits', () => {
		expect(nextPipelinePollMs(run('in_progress'), { error: true })).toBeNull();
		expect(nextPipelinePollMs(null, { rateLimited: true })).toBeNull();
	});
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

describe('runPill', () => {
	const published = { status: 'published' as const, runStatus: null, runConclusion: null };
	it('says nothing for drafts', () => expect(runPill({ ...published, status: 'draft' })).toBeNull());
	it('says nothing for failed publishes', () => expect(runPill({ ...published, status: 'failed' })).toBeNull());
	it('waits for the pipeline when there is no run yet', () => expect(runPill(published)).toEqual({ label: 'Waiting for pipeline', tone: 'muted' }));
	it('queued', () => expect(runPill({ ...published, runStatus: 'queued' })).toEqual({ label: 'Queued', tone: 'muted' }));
	it('running', () => expect(runPill({ ...published, runStatus: 'in_progress' })).toEqual({ label: 'Running', tone: 'warn' }));
	it('succeeded', () => expect(runPill({ ...published, runStatus: 'completed', runConclusion: 'success' })).toEqual({ label: 'Succeeded', tone: 'go' }));
	it('failed', () => expect(runPill({ ...published, runStatus: 'completed', runConclusion: 'failure' })).toEqual({ label: 'Failed', tone: 'stop' }));
	it('cancelled', () => expect(runPill({ ...published, runStatus: 'completed', runConclusion: 'cancelled' })).toEqual({ label: 'Cancelled', tone: 'muted' }));
});
