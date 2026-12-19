import type { Pipeline, PipelineJob, Release } from './types';

export const ACTIVE_POLL_MS = 10_000;
export const SETTLED_POLL_MS = 30_000;
const ACTIVE_RUN_STATUSES = ['queued', 'in_progress', 'waiting', 'requested', 'pending'];
const SECONDS_PER_MINUTE = 60;
const SECONDS_PER_HOUR = 3600;
const MS_PER_SECOND = 1000;

export type JobState = 'queued' | 'in progress' | 'success' | 'failure' | 'cancelled' | 'skipped';

export function pipelineDelay(p: Pipeline | null): number {
	if (!p || !p.found || ACTIVE_RUN_STATUSES.includes(p.status)) return ACTIVE_POLL_MS;
	return SETTLED_POLL_MS;
}

export function nextPipelinePollMs(p: Pipeline | null, opts?: { error?: boolean; rateLimited?: boolean }): number | null {
	if (opts?.error || opts?.rateLimited) return null;
	if (p?.found && p.status === 'completed') return null;
	return pipelineDelay(p);
}

export function formatDuration(startedAt: string | null, completedAt: string | null, now = new Date()): string {
	if (!startedAt) return '';
	const end = completedAt ? new Date(completedAt) : now;
	const seconds = Math.max(0, Math.round((end.getTime() - new Date(startedAt).getTime()) / MS_PER_SECOND));
	if (seconds < SECONDS_PER_MINUTE) return `${seconds}s`;
	if (seconds < SECONDS_PER_HOUR) return `${Math.floor(seconds / SECONDS_PER_MINUTE)}m ${seconds % SECONDS_PER_MINUTE}s`;
	return `${Math.floor(seconds / SECONDS_PER_HOUR)}h ${Math.floor((seconds % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE)}m`;
}

export function jobState(job: Pick<PipelineJob, 'status' | 'conclusion'>): JobState {
	if (job.status === 'in_progress') return 'in progress';
	if (job.status !== 'completed') return 'queued';
	if (job.conclusion === 'success' || job.conclusion === 'cancelled' || job.conclusion === 'skipped') return job.conclusion;
	return 'failure';
}

export type RunPill = { label: 'Waiting for pipeline' | 'Queued' | 'Running' | 'Succeeded' | 'Failed' | 'Cancelled'; tone: 'go' | 'warn' | 'stop' | 'muted' };

export function runPill(r: Pick<Release, 'status' | 'runStatus' | 'runConclusion'>): RunPill | null {
	if (r.status !== 'published') return null;
	if (!r.runStatus) return { label: 'Waiting for pipeline', tone: 'muted' };
	if (r.runStatus === 'in_progress') return { label: 'Running', tone: 'warn' };
	if (r.runStatus !== 'completed') return { label: 'Queued', tone: 'muted' };
	if (r.runConclusion === 'success') return { label: 'Succeeded', tone: 'go' };
	if (r.runConclusion === 'cancelled') return { label: 'Cancelled', tone: 'muted' };
	return { label: 'Failed', tone: 'stop' };
}
