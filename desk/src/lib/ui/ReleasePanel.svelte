<script lang="ts">
	import { goto } from '$app/navigation';
	import Button from '$ds/actions/Button.svelte';
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { BUILD_TYPE_OPTIONS, buildTypeLabel, CATEGORY_OPTIONS, environmentOf, nativeTagPreview, nativeVersionsUrl, noNativeVersionsCopy } from '$lib/domain/release-view';
	import type { BranchInfo, NativeBuildType, Release, ReleaseCategory } from '$lib/domain/types';
	import Peek from './Peek.svelte';
	import Select from './Select.svelte';

	type ReleasableBranch = BranchInfo & { previousTag: string | null };
	type Loaded = { list: ReleasableBranch[]; tags: string[]; error: string | null };
	type Props = { open: boolean; branches: Promise<Loaded> | null; picked: string | null; onretry: () => void; onclose: () => void };
	let { open, branches, picked, onretry, onclose }: Props = $props();

	const SHA_LENGTH = 7;
	const ENVIRONMENT: Record<BranchInfo['kind'], string> = { staging: 'Staging', release: 'Production' };
	const VERSIONS_FAILED = 'Couldn’t load version suggestions. Try again.';
	let list = $state<ReleasableBranch[]>([]);
	let tags = $state<string[]>([]);
	let pickedCategory = $state<string>('platform');
	let pickedBuildType = $state<string>('release');
	let version = $state('');
	let suggestions = $state<string[]>([]);
	let versionsLoading = $state(false);
	let versionsError = $state<string | null>(null);
	let versionsAttempt = $state(0);
	let loadError = $state<string | null>(null);
	let loading = $state(true);
	let branch = $state('');
	let message = $state('');
	let creating = $state(false);

	const chosen = $derived(list.find((b) => b.name === branch) ?? null);
	const options = $derived(list.map((b) => ({ value: b.name, label: b.name })));
	const category = $derived<ReleaseCategory>(pickedCategory === 'native' ? 'native' : 'platform');
	const buildType = $derived<NativeBuildType>(pickedBuildType === 'debug' ? 'debug' : 'release');
	const native = $derived(category === 'native');
	const environment = $derived(chosen ? environmentOf(chosen.kind) : null);
	const versionOptions = $derived(suggestions.map((s) => ({ value: s, label: s })));
	const noVersionsCopy = $derived(native && environment ? noNativeVersionsCopy(environment, suggestions) : null);
	const nativeTag = $derived(native && environment && version ? nativeTagPreview(environment, version, tags, buildType) : null);
	const ready = $derived(native ? Boolean(version) && !versionsLoading && !versionsError : chosen?.nextTag.available === true);

	$effect(() => {
		if (!native || !environment) return;
		versionsAttempt;
		let cancelled = false;
		versionsLoading = true;
		versionsError = null;
		fetch(nativeVersionsUrl(environment))
			.then(async (res) => {
				const json = await res.json().catch(() => ({}));
				if (cancelled) return;
				if (!res.ok) {
					versionsError = json.message ?? VERSIONS_FAILED;
					suggestions = [];
					return;
				}
				suggestions = (json as { suggestions: string[] }).suggestions;
				if (!suggestions.includes(version)) version = suggestions[0] ?? '';
			})
			.catch(() => {
				if (!cancelled) versionsError = VERSIONS_FAILED;
			})
			.finally(() => {
				if (!cancelled) versionsLoading = false;
			});
		return () => {
			cancelled = true;
		};
	});

	$effect(() => {
		let cancelled = false;
		loading = true;
		loadError = null;
		Promise.resolve(branches)
			.then((result) => {
				if (cancelled || !result) return;
				list = result.list;
				tags = result.tags;
				loadError = result.error;
				const wanted = picked && result.list.some((b) => b.name === picked) ? picked : result.list[0]?.name;
				if (!result.list.some((b) => b.name === branch)) branch = wanted ?? '';
			})
			.catch(() => {
				if (!cancelled) loadError = 'Couldn’t load branches. Try again.';
			})
			.finally(() => {
				if (!cancelled) loading = false;
			});
		return () => {
			cancelled = true;
		};
	});

	async function draft() {
		creating = true;
		message = '';
		try {
			const res = await fetch('/api/releases', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(native ? { category, branch, version, buildType } : { category, branch }) });
			const json = await res.json().catch(() => ({}));
			if (res.status === 422) {
				message = json.errors?.branch ?? json.errors?.version ?? json.errors?.buildType ?? Object.values<string>(json.errors ?? {})[0] ?? 'Pick a branch.';
				return;
			}
			if (!res.ok) {
				message = json.message ?? 'Couldn’t draft the notes. Try again.';
				return;
			}
			await goto(`/releases/${(json as Release).id}`);
		} catch {
			message = 'You seem to be offline. Nothing was created.';
		} finally {
			creating = false;
		}
	}
</script>

<Peek {open} title="New release" {onclose}>
	{#snippet meta()}<span>New release</span>{/snippet}
	<div class="flex flex-col gap-5">
		{#if loading}
			<div class="flex flex-col gap-3" aria-busy="true" aria-label="Loading branches">
				<div class="h-8.5 w-full animate-pulse rounded-sm bg-surface-2 motion-reduce:animate-none"></div>
				<div class="h-24 w-full animate-pulse rounded-md bg-surface-2 motion-reduce:animate-none"></div>
			</div>
		{:else if loadError}
			<div role="alert" class="flex flex-wrap items-center gap-3 rounded-md border border-danger bg-danger-bg px-4 py-3">
				<p class="min-w-0 flex-1 text-ui text-danger">{loadError}</p>
				<Button variant="secondary" label="Retry" onclick={onretry} />
			</div>
		{:else if !list.length}
			<div class="rounded-md border border-dashed border-border-strong px-6 py-10 text-center">
				<p class="text-ui font-medium">No release branches yet.</p>
				<p class="mt-1 text-caption text-text-2">Cut a staging branch first, then release it here.</p>
				<div class="mt-4 flex justify-center"><Button variant="secondary" label="Go to Branches" href="/branches" /></div>
			</div>
		{:else}
			<FilterTabs label="Kind of release" options={CATEGORY_OPTIONS} bind:value={pickedCategory} />
			<Select label="Branch" bind:value={branch} {options} disabled={creating} />
			{#if native}
				<FilterTabs label="Release type" options={BUILD_TYPE_OPTIONS} bind:value={pickedBuildType} />
				{#if versionsLoading}
					<div class="flex flex-col gap-1.5" aria-busy="true" aria-label="Loading versions">
						<div class="h-4 w-16 animate-pulse rounded-sm bg-surface-2 motion-reduce:animate-none"></div>
						<div class="h-8.5 w-full animate-pulse rounded-sm bg-surface-2 motion-reduce:animate-none"></div>
					</div>
				{:else if versionsError}
					<div role="alert" class="flex flex-wrap items-center gap-3 rounded-md border border-danger bg-danger-bg px-4 py-3">
						<p class="min-w-0 flex-1 text-ui text-danger">{versionsError}</p>
						<Button variant="secondary" label="Retry" onclick={() => versionsAttempt++} />
					</div>
				{:else if noVersionsCopy}
					<p class="rounded-md border border-border bg-surface-2 px-4 py-3 text-ui text-text-2">{noVersionsCopy}</p>
				{:else}
					<Select label="Version" bind:value={version} options={versionOptions} disabled={creating} />
				{/if}
			{/if}
			{#if chosen}
				<dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2.5 rounded-md border border-border bg-surface-2 p-3.5 text-caption">
					<dt class="text-text-3">Environment</dt>
					<dd class="text-text">{ENVIRONMENT[chosen.kind]}</dd>
					{#if native}
						<dt class="text-text-3">Release type</dt>
						<dd class="text-text">{buildTypeLabel(buildType)}</dd>
					{/if}
					<dt class="text-text-3">Tag</dt>
					<dd class="font-mono text-text">{native ? (nativeTag ?? 'Pick a version') : chosen.nextTag.tag}</dd>
					<dt class="text-text-3">Head</dt>
					<dd class="flex min-w-0 items-baseline gap-2">
						<span class="shrink-0 font-mono text-text-2">{chosen.sha.slice(0, SHA_LENGTH)}</span>
						<span class="min-w-0 break-words text-text-2">{chosen.message}</span>
					</dd>
					{#if !native}
						<dt class="text-text-3">Previous tag</dt>
						<dd class="font-mono text-text-2">{chosen.previousTag ?? 'None yet'}</dd>
					{/if}
				</dl>
				{#if !native && !chosen.nextTag.available}<p class="text-caption text-text-2">v{chosen.version} is already released.</p>{/if}
			{/if}
			<p class="text-caption text-text-3">Drafting generates the notes from GitHub and saves them here. Nothing is created on GitHub until you publish.</p>
		{/if}
		{#if message}<p role="alert" class="rounded-sm bg-danger-bg px-3 py-2 text-caption text-danger">{message}</p>{/if}
	</div>
	{#snippet footer()}
		<span class="flex-1"></span>
		<Button variant="ghost" label="Cancel" onclick={onclose} />
		<Button label="Draft notes" loading={creating} disabled={creating || loading || !chosen || !ready} onclick={draft} />
	{/snippet}
</Peek>
