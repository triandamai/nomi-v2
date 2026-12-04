<script lang="ts">
	import { invalidateAll } from '$app/navigation';
	import Button from '$ds/actions/Button.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import { parseVersion } from '$lib/domain/semver';
	import type { BranchInfo, BranchOptions } from '$lib/domain/types';
	import Peek from './Peek.svelte';
	import Select from './Select.svelte';
	import { toast } from './client.svelte';

	type Kind = BranchInfo['kind'];
	type Props = { open: boolean; onclose: () => void };
	let { open, onclose }: Props = $props();

	const MAIN = 'main';
	const SHA_LENGTH = 7;
	const KINDS: { kind: Kind; label: string }[] = [
		{ kind: 'staging', label: 'Staging' },
		{ kind: 'release', label: 'Release' },
	];
	let kind = $state<Kind>('staging');
	let version = $state('');
	let source = $state(MAIN);
	let options = $state<BranchOptions | null>(null);
	let loadingOptions = $state(false);
	let versionError = $state('');
	let message = $state('');
	let creating = $state(false);
	let requestId = 0;

	const branch = $derived(`${kind}/${version.trim() || '…'}`);
	const sourceOptions = $derived((options?.sources ?? [source]).map((name) => ({ value: name, label: name })));
	const sourceHead = $derived(options?.heads[source] ?? null);

	function sourceFor(wanted: Kind, v: string, loaded: BranchOptions): string {
		const staging = `staging/${v.trim()}`;
		return wanted === 'release' && loaded.sources.includes(staging) ? staging : MAIN;
	}

	function pickVersion(v: string) {
		version = v;
		if (options) source = sourceFor(kind, v, options);
	}

	$effect(() => {
		if (!open) return;
		const current = ++requestId;
		const wanted = kind;
		loadingOptions = true;
		message = '';
		versionError = '';
		fetch(`/api/branches/options?kind=${wanted}`)
			.then(async (res) => {
				const json = await res.json().catch(() => ({}));
				if (current !== requestId) return;
				if (!res.ok) {
					message = json.message ?? 'Couldn’t load version suggestions.';
					return;
				}
				const previousFirst = options?.suggestions[0] ?? '';
				const loaded = json as BranchOptions;
				options = loaded;
				const typed = version.trim();
				const invalidForKind = parseVersion(typed) === null || loaded.sources.includes(`${wanted}/${typed}`);
				if (typed === previousFirst || invalidForKind) version = loaded.suggestions[0] ?? '';
				source = sourceFor(wanted, version, loaded);
			})
			.catch(() => {
				if (current === requestId) message = 'Couldn’t reach desk. Check the network and try again.';
			})
			.finally(() => {
				if (current === requestId) loadingOptions = false;
			});
	});

	async function create() {
		creating = true;
		message = '';
		versionError = '';
		const name = branch;
		const from = source;
		try {
			const res = await fetch('/api/branches', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ kind, version: version.trim(), source: from }) });
			const json = await res.json().catch(() => ({}));
			if (res.status === 422) {
				versionError = json.errors?.version ?? Object.values<string>(json.errors ?? {})[0] ?? 'Check the version.';
				return;
			}
			if (!res.ok) {
				message = json.message ?? 'Couldn’t create the branch. Try again.';
				return;
			}
			onclose();
			await invalidateAll();
			toast(`Cut ${name} from ${from}.`);
		} catch {
			message = 'You seem to be offline. Nothing was created.';
		} finally {
			creating = false;
		}
	}
</script>

<Peek {open} title="New branch" {onclose}>
	{#snippet meta()}<span>New branch</span>{/snippet}
	<div class="flex flex-col gap-5">
		<div role="group" aria-label="Branch type" class="grid h-9 grid-cols-2 rounded-sm border border-border-strong bg-surface-2 p-0.5">
			{#each KINDS as k (k.kind)}
				<button type="button" aria-pressed={kind === k.kind} onclick={() => (kind = k.kind)} class={['rounded-xs text-ui', kind === k.kind ? 'bg-surface font-medium text-text shadow-sm' : 'text-text-2 hover:text-text']}>{k.label}</button>
			{/each}
		</div>
		<div class="flex flex-col gap-2">
			<TextField label="Version" bind:value={() => version, pickVersion} mono placeholder="0.2.0" error={versionError || undefined} disabled={loadingOptions} />
			{#if loadingOptions}
				<div class="h-6 w-40 animate-pulse rounded-xs bg-surface-2 motion-reduce:animate-none"></div>
			{:else if options?.suggestions.length}
				<div class="flex flex-wrap gap-1.5" aria-label="Suggested versions">
					{#each options.suggestions as s (s)}
						<button type="button" aria-pressed={version === s} onclick={() => pickVersion(s)} class={['h-6.5 rounded-xs border px-2 font-mono text-caption', version === s ? 'border-accent bg-accent-bg text-accent' : 'border-border-strong text-text-2 hover:text-text']}>{s}</button>
					{/each}
				</div>
			{/if}
		</div>
		<div class="flex flex-col gap-1.5">
			<Select label="Source" bind:value={source} options={sourceOptions} disabled={loadingOptions} />
			{#if loadingOptions}
				<div class="h-4 w-56 animate-pulse rounded-xs bg-surface-2 motion-reduce:animate-none"></div>
			{:else if sourceHead}
				<p class="flex min-w-0 gap-2 text-caption text-text-2">
					<span class="font-mono text-text-3">{sourceHead.sha.slice(0, SHA_LENGTH)}</span>
					<span class="min-w-0 truncate">{sourceHead.message}</span>
				</p>
			{/if}
		</div>
		{#if message}<p role="alert" class="rounded-sm bg-danger-bg px-3 py-2 text-caption text-danger">{message}</p>{/if}
	</div>
	{#snippet footer()}
		<span class="flex-1"></span>
		<Button variant="ghost" label="Cancel" onclick={onclose} />
		<Button label={`Create ${branch}`} loading={creating} disabled={creating || loadingOptions || !version.trim()} onclick={create} />
	{/snippet}
</Peek>
