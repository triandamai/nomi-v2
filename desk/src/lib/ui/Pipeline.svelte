<script lang="ts">
	import { ExternalLink } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { formatDuration, jobState, type JobState } from '$lib/domain/pipeline';
	import type { Release } from '$lib/domain/types';
	import Pill, { type Tone } from './Pill.svelte';
	import { pollPipeline } from './poll-pipeline.svelte';

	let { release }: { release: Pick<Release, 'id' | 'tag' | 'environment'> } = $props();

	const WORKFLOW: Record<Release['environment'], string> = { staging: 'Staging', production: 'Release' };
	const TONE: Record<JobState, Tone> = { queued: 'muted', 'in progress': 'warn', success: 'go', failure: 'stop', cancelled: 'muted', skipped: 'muted' };
	const SKELETON_ROWS = [0, 1, 2];

	const releaseId = $derived(release.id);
	let attempt = $state(0);
	let poll = $state.raw<ReturnType<typeof pollPipeline> | null>(null);

	$effect(() => {
		attempt;
		const current = pollPipeline(releaseId);
		poll = current;
		return () => current.stop();
	});

	const pipeline = $derived(poll?.value ?? null);
	const run = $derived(pipeline?.found ? pipeline : null);
	const runState = $derived(run ? jobState(run) : null);
</script>

<section class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4" aria-label="Pipeline">
	<div class="flex flex-wrap items-center gap-2">
		<h2 class="text-ui font-medium">{WORKFLOW[release.environment]} pipeline</h2>
		{#if runState}<Pill tone={TONE[runState]} label={runState} />{/if}
		<span class="flex-1"></span>
		{#if run}<Button variant="ghost" label="Open run on GitHub" iconEnd={ExternalLink} href={run.url} external />{/if}
	</div>
	{#if poll?.error}
		<div role="alert" class="flex flex-wrap items-center gap-3 rounded-md border border-danger bg-danger-bg px-4 py-3">
			<p class="min-w-0 flex-1 text-ui text-danger">{poll.error}</p>
			<Button variant="secondary" label="Retry" onclick={() => attempt++} />
		</div>
	{:else if !run}
		<p class="text-caption text-text-2" aria-live="polite">Looking for the {WORKFLOW[release.environment]} run for {release.tag}…</p>
		<div class="flex flex-col gap-2" aria-busy="true">
			{#each SKELETON_ROWS as i (i)}<div class="h-9 animate-pulse rounded-sm bg-surface-2 motion-reduce:animate-none"></div>{/each}
		</div>
	{:else if run.jobs.length}
		<ul class="flex flex-col divide-y divide-border">
			{#each run.jobs as job (job.url)}
				{@const state = jobState(job)}
				<li class="flex flex-wrap items-center gap-x-3 gap-y-1 py-2">
					<span class="min-w-0 flex-1 basis-48 text-ui break-words">{job.name}</span>
					<Pill tone={TONE[state]} label={state} />
					<span class="w-16 font-mono text-caption text-text-3 tabular-nums">{formatDuration(job.startedAt, job.completedAt)}</span>
					<a href={job.url} target="_blank" rel="noopener noreferrer" class="text-caption text-text-2 underline-offset-2 hover:text-text hover:underline">Open job on GitHub</a>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="text-caption text-text-2">The run has started. Its jobs appear here once GitHub queues them.</p>
	{/if}
</section>
