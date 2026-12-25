<script lang="ts">
	import { goto, invalidate } from '$app/navigation';
	import { Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { fmtDateTime } from '$lib/domain/dates';
	import { runPill } from '$lib/domain/pipeline';
	import { CATEGORY_OPTIONS, asCategory, buildTypeLabel, categoryLabel, emptyCopy } from '$lib/domain/release-view';
	import { compareVersions, parseVersion } from '$lib/domain/semver';
	import type { Release, ReleaseCategory } from '$lib/domain/types';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Pill, { type Tone } from '$lib/ui/Pill.svelte';
	import ReleasePanel from '$lib/ui/ReleasePanel.svelte';
	import ReleaseStrategyButton from '$lib/ui/ReleaseStrategyButton.svelte';

	let { data } = $props();
	let panelOpen = $state(false);
	let shown = $state<string>('platform');
	const category = $derived<ReleaseCategory>(asCategory(shown));

	const STATUS: Record<Release['status'], { tone: Tone; label: string }> = {
		draft: { tone: 'info', label: 'Draft' },
		failed: { tone: 'stop', label: 'Failed' },
		published: { tone: 'go', label: 'Published' },
	};
	const ENVIRONMENT: Record<Release['environment'], string> = { staging: 'Staging', production: 'Production' };

	let runs = $state<Record<number, Pick<Release, 'runStatus' | 'runConclusion'>>>({});

	$effect(() => {
		let cancelled = false;
		data.runs
			?.then((refreshed) => {
				if (!cancelled) runs = refreshed;
			})
			.catch(() => {});
		return () => {
			cancelled = true;
		};
	});

	$effect(() => {
		if (data.picked && data.connected) panelOpen = true;
	});

	const groups = $derived.by(() => {
		const byVersion = new Map<string, Release[]>();
		for (const r of data.releases.filter((x) => x.category === category)) byVersion.set(r.version, [...(byVersion.get(r.version) ?? []), r]);
		return [...byVersion.entries()]
			.map(([version, releases]) => ({ version, releases, parsed: parseVersion(version) }))
			.sort((a, b) => (a.parsed && b.parsed ? compareVersions(b.parsed, a.parsed) : b.version.localeCompare(a.version)));
	});

	function closePanel() {
		panelOpen = false;
		if (data.picked) goto('/releases', { replaceState: true, noScroll: true, keepFocus: true });
	}
</script>

<PageHeader title="Releases" sub="Draft the notes, collect approvals, publish the tag, and watch the pipeline.">
	{#snippet actions()}
		<ReleaseStrategyButton />
		{#if data.connected}<Button label="New release" iconStart={Plus} onclick={() => (panelOpen = true)} />{/if}
	{/snippet}
</PageHeader>

{#if !data.connected}
	<div class="mb-6 rounded-md border border-dashed border-border-strong px-6 py-5 text-center">
		<p class="text-ui font-medium">GitHub isn’t connected. Set DESK_GITHUB_TOKEN.</p>
	</div>
{/if}

<div class="mb-5 flex overflow-x-auto [&>[role=radiogroup]]:max-w-none"><FilterTabs label="App" options={CATEGORY_OPTIONS} bind:value={shown} /></div>

{#if groups.length}
	<div class="flex flex-col gap-6">
		{#each groups as g (g.version)}
			<section class="flex flex-col gap-2" aria-label={`Version ${g.version}`}>
				<h2 class="font-mono text-caption text-text-3">v{g.version}</h2>
				<ul class="flex flex-col gap-2">
					{#each g.releases as r (r.id)}
						{@const run = runPill({ ...r, ...runs[r.id] })}
						<li>
							<a href={`/releases/${r.id}`} class="flex flex-wrap items-center gap-x-4 gap-y-2 rounded-md border border-border bg-surface p-3.5 hover:border-border-strong">
								<div class="flex min-w-0 flex-1 basis-80 flex-col gap-1">
									<div class="flex flex-wrap items-center gap-2">
										<span class="font-mono text-ui font-medium break-all">{r.tag}</span>
										<Pill tone={STATUS[r.status].tone} label={STATUS[r.status].label} />
										{#if r.category !== 'platform'}
											<Pill tone="info" label={categoryLabel(r.category)} />
										{/if}
										{#if r.category === 'native'}
											<Pill tone={r.buildType === 'debug' ? 'warn' : 'muted'} label={buildTypeLabel(r.buildType)} />
										{/if}
										{#if run}<Pill tone={run.tone} label={run.label} />{/if}
									</div>
									<p class="text-caption text-text-2">
										{ENVIRONMENT[r.environment]} · <span class="font-mono">{r.branch}</span> · {r.status === 'published' ? `${r.publishedByName} · ${fmtDateTime(r.publishedAt)}` : `${r.createdByName} · ${fmtDateTime(r.createdAt)}`}
									</p>
								</div>
							</a>
						</li>
					{/each}
				</ul>
			</section>
		{/each}
	</div>
{:else}
	<div class="rounded-md border border-dashed border-border-strong px-6 py-12 text-center">
		<p class="text-ui font-medium">{emptyCopy(category)}</p>
		{#if data.connected}<div class="mt-4 flex justify-center"><Button label="New release" iconStart={Plus} onclick={() => (panelOpen = true)} /></div>{/if}
	</div>
{/if}

<ReleasePanel open={panelOpen} branches={data.branches} picked={data.picked} initialCategory={category} onretry={() => invalidate('desk:releases')} onclose={closePanel} />
