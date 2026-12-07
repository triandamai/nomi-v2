<script lang="ts">
	import { invalidate } from '$app/navigation';
	import { GitBranch, Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import type { BranchInfo } from '$lib/domain/types';
	import BranchPanel from '$lib/ui/BranchPanel.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Pill, { type Tone } from '$lib/ui/Pill.svelte';
	import ReleaseStrategyButton from '$lib/ui/ReleaseStrategyButton.svelte';

	let { data } = $props();
	let panelOpen = $state(false);
	let firstSuggestion = $state('0.1.10');

	const SHA_LENGTH = 7;
	const CI: Record<BranchInfo['ci'], { tone: Tone; label: string }> = {
		success: { tone: 'go', label: 'Passing' },
		failure: { tone: 'stop', label: 'Failing' },
		pending: { tone: 'warn', label: 'Running' },
		none: { tone: 'muted', label: 'No checks' },
	};
	const SKELETON_ROWS = [0, 1, 2];

	$effect(() => {
		let cancelled = false;
		data.branches
			?.then((result) => {
				if (cancelled || result.error || result.list.length) return;
				return fetch('/api/branches/options?kind=staging')
					.then((res) => (res.ok ? res.json() : null))
					.then((json) => {
						if (!cancelled && json?.suggestions?.[0]) firstSuggestion = json.suggestions[0];
					});
			})
			.catch(() => {});
		return () => (cancelled = true);
	});
</script>

<PageHeader title="Branches" sub="Every staging and release branch, with the state of its latest commit.">
	{#snippet actions()}
		<ReleaseStrategyButton />
		{#if data.connected}<Button label="New branch" iconStart={Plus} onclick={() => (panelOpen = true)} />{/if}
	{/snippet}
</PageHeader>

{#snippet skeletons()}
	<div class="flex flex-col gap-2" aria-busy="true" aria-label="Loading branches">
		{#each SKELETON_ROWS as i (i)}
			<div class="flex flex-col gap-2 rounded-md border border-border bg-surface p-3.5">
				<div class="h-4 w-40 animate-pulse rounded-xs bg-surface-2 motion-reduce:animate-none"></div>
				<div class="h-3.5 w-72 max-w-full animate-pulse rounded-xs bg-surface-2 motion-reduce:animate-none"></div>
			</div>
		{/each}
	</div>
{/snippet}

{#if !data.connected}
	<div class="rounded-md border border-dashed border-border-strong px-6 py-12 text-center">
		<p class="text-ui font-medium">GitHub isn’t connected. Set DESK_GITHUB_TOKEN.</p>
	</div>
{:else}
	{#await data.branches}
		{@render skeletons()}
	{:then loaded}
		{@const result = loaded!}
		{#if result.error}
			<div role="alert" class="flex flex-wrap items-center gap-3 rounded-md border border-danger bg-danger-bg px-4 py-3">
				<p class="min-w-0 flex-1 text-ui text-danger">{result.error}</p>
				<Button variant="secondary" label="Retry" onclick={() => invalidate('desk:branches')} />
			</div>
		{:else if result.list.length}
			<ul class="flex flex-col gap-2">
				{#each result.list as b (b.name)}
					<li class="flex flex-wrap items-center gap-x-4 gap-y-2 rounded-md border border-border bg-surface p-3.5">
						<div class="flex min-w-0 flex-1 basis-80 flex-col gap-1">
							<div class="flex flex-wrap items-center gap-2">
								<GitBranch size={14} strokeWidth={1.75} class="shrink-0 text-text-3" />
								<span class="font-mono text-ui font-medium break-all">{b.name}</span>
								<Pill tone={CI[b.ci].tone} label={CI[b.ci].label} />
							</div>
							<p class="flex min-w-0 items-baseline gap-2 text-caption text-text-2">
								<span class="shrink-0 font-mono text-text-3">{b.sha.slice(0, SHA_LENGTH)}</span>
								<span class="truncate">{b.message}</span>
							</p>
						</div>
						<div class="flex shrink-0 flex-col gap-0.5 text-caption max-sm:w-full">
							<span class="text-text-3">Latest tag</span>
							<span class="font-mono text-text-2">{b.latestTag ?? 'None yet'}</span>
						</div>
						<div class="flex shrink-0 flex-wrap items-center gap-2 max-sm:w-full">
							<Button variant="secondary" label="Release this branch" href={`/releases?branch=${encodeURIComponent(b.name)}`} />
							<Button variant="ghost" label="Open a PR into it" href={`${data.repo}/compare/${b.name}...main`} external />
						</div>
					</li>
				{/each}
			</ul>
		{:else}
			<div class="rounded-md border border-dashed border-border-strong px-6 py-12 text-center">
				<p class="text-ui font-medium">No release branches yet.</p>
				<p class="mt-1 text-caption text-text-2">Cut staging/{firstSuggestion} from main.</p>
				<div class="mt-4 flex justify-center"><Button label={`Create staging/${firstSuggestion}`} iconStart={Plus} onclick={() => (panelOpen = true)} /></div>
			</div>
		{/if}
	{:catch}
		<div role="alert" class="flex flex-wrap items-center gap-3 rounded-md border border-danger bg-danger-bg px-4 py-3">
			<p class="min-w-0 flex-1 text-ui text-danger">Couldn’t load branches. Try again.</p>
			<Button variant="secondary" label="Retry" onclick={() => invalidate('desk:branches')} />
		</div>
	{/await}
{/if}

<BranchPanel open={panelOpen} onclose={() => (panelOpen = false)} />
