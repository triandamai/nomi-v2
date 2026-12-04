<script lang="ts">
	import { goto } from '$app/navigation';
	import Button from '$ds/actions/Button.svelte';
	import type { BranchInfo, Release } from '$lib/domain/types';
	import Peek from './Peek.svelte';
	import Select from './Select.svelte';

	type ReleasableBranch = BranchInfo & { previousTag: string | null };
	type Loaded = { list: ReleasableBranch[]; error: string | null };
	type Props = { open: boolean; branches: Promise<Loaded> | null; picked: string | null; onretry: () => void; onclose: () => void };
	let { open, branches, picked, onretry, onclose }: Props = $props();

	const SHA_LENGTH = 7;
	const ENVIRONMENT: Record<BranchInfo['kind'], string> = { staging: 'Staging', release: 'Production' };
	let list = $state<ReleasableBranch[]>([]);
	let loadError = $state<string | null>(null);
	let loading = $state(true);
	let branch = $state('');
	let message = $state('');
	let creating = $state(false);

	const chosen = $derived(list.find((b) => b.name === branch) ?? null);
	const options = $derived(list.map((b) => ({ value: b.name, label: b.name })));

	$effect(() => {
		let cancelled = false;
		loading = true;
		loadError = null;
		Promise.resolve(branches)
			.then((result) => {
				if (cancelled || !result) return;
				list = result.list;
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
			const res = await fetch('/api/releases', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ branch }) });
			const json = await res.json().catch(() => ({}));
			if (res.status === 422) {
				message = json.errors?.branch ?? Object.values<string>(json.errors ?? {})[0] ?? 'Pick a branch.';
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
			<Select label="Branch" bind:value={branch} {options} disabled={creating} />
			{#if chosen}
				<dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2.5 rounded-md border border-border bg-surface-2 p-3.5 text-caption">
					<dt class="text-text-3">Environment</dt>
					<dd class="text-text">{ENVIRONMENT[chosen.kind]}</dd>
					<dt class="text-text-3">Tag</dt>
					<dd class="font-mono text-text">{chosen.nextTag.tag}</dd>
					<dt class="text-text-3">Head</dt>
					<dd class="flex min-w-0 items-baseline gap-2">
						<span class="shrink-0 font-mono text-text-2">{chosen.sha.slice(0, SHA_LENGTH)}</span>
						<span class="min-w-0 break-words text-text-2">{chosen.message}</span>
					</dd>
					<dt class="text-text-3">Previous tag</dt>
					<dd class="font-mono text-text-2">{chosen.previousTag ?? 'None yet'}</dd>
				</dl>
				{#if !chosen.nextTag.available}<p class="text-caption text-text-2">v{chosen.version} is already released.</p>{/if}
			{/if}
			<p class="text-caption text-text-3">Drafting generates the notes from GitHub and saves them here. Nothing is created on GitHub until you publish.</p>
		{/if}
		{#if message}<p role="alert" class="rounded-sm bg-danger-bg px-3 py-2 text-caption text-danger">{message}</p>{/if}
	</div>
	{#snippet footer()}
		<span class="flex-1"></span>
		<Button variant="ghost" label="Cancel" onclick={onclose} />
		<Button label="Draft notes" loading={creating} disabled={creating || loading || !chosen || !chosen.nextTag.available} onclick={draft} />
	{/snippet}
</Peek>
