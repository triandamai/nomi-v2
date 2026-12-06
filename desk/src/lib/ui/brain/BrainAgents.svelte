<script lang="ts">
	import { Copy, ExternalLink, RefreshCw } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { AGENT_BRIEFS, AGENT_HARNESS_STEPS } from '$lib/domain/brain';
	import Pill from '$lib/ui/Pill.svelte';
	import Section from '$lib/ui/Section.svelte';
	import { toast } from '$lib/ui/client.svelte';

	let { origin, hasBearerToken }: { origin: string; hasBearerToken: boolean } = $props();

	let selectedBriefId = $state(AGENT_BRIEFS[0].id);
	let previewFormat = $state<'llms' | 'full' | 'json'>('llms');
	let previewText = $state('');
	let loading = $state(false);
	let loadError = $state('');

	const BRIEF_OPTIONS = AGENT_BRIEFS.map((b) => ({ value: b.id, label: b.role.replace(/\s*\(.+\)$/, '') }));
	const selectedBrief = $derived(AGENT_BRIEFS.find((b) => b.id === selectedBriefId) ?? AGENT_BRIEFS[0]);

	const ENDPOINTS = $derived([
		{ id: 'llms' as const, label: 'llms.txt', path: '/api/brain/llms.txt', detail: 'Compact agent index and non-negotiable guardrails.' },
		{ id: 'full' as const, label: 'llms-full.txt', path: '/api/brain/llms-full.txt', detail: 'Complete verified context including live Portal team and Launch Plan.' },
		{ id: 'json' as const, label: 'context.json', path: '/api/brain/context.json', detail: 'Structured JSON payload for subagent pipelines and scripts.' },
	]);

	const curlCommand = $derived(
		`curl -H "Authorization: Bearer $DESK_BRAIN_TOKEN" ${origin.replace(/\/$/, '')}/api/brain/llms-full.txt`,
	);

	async function copyText(text: string, label: string) {
		try {
			await navigator.clipboard.writeText(text);
			toast(label);
		} catch {
			toast('Select the text and copy it');
		}
	}

	async function loadPreview(kind: 'llms' | 'full' | 'json') {
		previewFormat = kind;
		loading = true;
		loadError = '';
		const ep = ENDPOINTS.find((e) => e.id === kind) ?? ENDPOINTS[0];
		try {
			const res = await fetch(ep.path);
			if (!res.ok) throw new Error(`HTTP ${res.status}`);
			const text = await res.text();
			previewText = kind === 'json' ? JSON.stringify(JSON.parse(text), null, 2) : text;
		} catch (err) {
			loadError = err instanceof Error ? err.message : 'Could not load feed.';
			previewText = '';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		loadPreview('llms');
	});
</script>

<div class="flex flex-col gap-8">
	<Section title="Agent harness setup" sub="Four rules to boot any AI agent cleanly on Nomi">
		<div class="grid gap-3 md:grid-cols-2">
			{#each AGENT_HARNESS_STEPS as item (item.step)}
				<div class="rounded-md border border-border bg-surface p-4">
					<div class="flex items-center gap-2">
						<span class="rounded-xs bg-accent-bg px-1.5 py-0.5 font-mono text-label font-medium text-accent">{item.step}</span>
						<h3 class="text-ui font-medium text-text">{item.title}</h3>
					</div>
					<p class="mt-2 text-caption leading-normal text-text-2">{item.detail}</p>
				</div>
			{/each}
		</div>
	</Section>

	<Section title="Role-scoped starter briefs" sub="Copy directly into Antigravity, Claude Code, Cursor, Codex, or subagents">
		<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
			<div class="flex flex-wrap items-center justify-between gap-3">
				<FilterTabs label="Agent brief role" options={BRIEF_OPTIONS} bind:value={selectedBriefId} />
				<Button variant="primary" label="Copy brief" iconStart={Copy} onclick={() => copyText(selectedBrief.prompt, 'Agent brief copied')} />
			</div>
			<p class="text-caption text-text-3">{selectedBrief.whenToUse}</p>
			<pre class="max-h-80 overflow-auto rounded-xs border border-border bg-bg p-3 font-mono text-caption leading-relaxed whitespace-pre-wrap text-text"><code>{selectedBrief.prompt}</code></pre>
		</div>
	</Section>

	<Section title="Machine-readable endpoints" sub="Authenticated by Desk session cookie or Authorization: Bearer DESK_BRAIN_TOKEN">
		{#snippet action()}
			<Pill tone={hasBearerToken ? 'go' : 'muted'} label={hasBearerToken ? 'Bearer token active' : 'Session auth only'} />
		{/snippet}
		<div class="flex flex-col gap-3">
			<div class="grid gap-2.5 md:grid-cols-3">
				{#each ENDPOINTS as ep (ep.id)}
					<div
						class={[
							'flex flex-col gap-2 rounded-md border bg-surface p-3.5',
							previewFormat === ep.id ? 'border-accent' : 'border-border',
						]}
					>
						<div class="flex items-center justify-between gap-2">
							<code class="font-mono text-caption font-medium text-text">{ep.label}</code>
							<a href={ep.path} target="_blank" rel="noreferrer" class="inline-flex items-center gap-1 text-caption text-text-3 hover:text-text">
								Raw <ExternalLink size={12} strokeWidth={1.5} />
							</a>
						</div>
						<p class="text-caption text-text-2">{ep.detail}</p>
						<div class="mt-auto flex items-center gap-2 pt-1">
							<Button variant="secondary" label="Preview" onclick={() => loadPreview(ep.id)} />
							<Button variant="ghost" label="Copy URL" onclick={() => copyText(`${origin.replace(/\/$/, '')}${ep.path}`, 'Endpoint URL copied')} />
						</div>
					</div>
				{/each}
			</div>

			<div class="rounded-md border border-border bg-surface p-3.5">
				<div class="flex flex-wrap items-center justify-between gap-2">
					<span class="font-mono text-label tracking-label text-text-3 uppercase">Headless agent fetch</span>
					<Button variant="secondary" label="Copy curl" iconStart={Copy} onclick={() => copyText(curlCommand, 'curl command copied')} />
				</div>
				<pre class="mt-2 overflow-x-auto rounded-xs bg-surface-2 px-2.5 py-2 font-mono text-caption text-text"><code>{curlCommand}</code></pre>
			</div>

			<div class="rounded-md border border-border bg-surface p-4">
				<div class="mb-2 flex flex-wrap items-center justify-between gap-2">
					<span class="font-mono text-label tracking-label text-text-3 uppercase">Live preview · {previewFormat}</span>
					<div class="flex items-center gap-2">
						{#if previewText}
							<Button variant="secondary" label="Copy output" iconStart={Copy} onclick={() => copyText(previewText, 'Live context copied')} />
						{/if}
						<Button variant="ghost" label="Refresh" iconStart={RefreshCw} onclick={() => loadPreview(previewFormat)} />
					</div>
				</div>
				{#if loading}
					<div class="rounded-xs bg-bg px-3 py-6 font-mono text-caption text-text-3">Loading live context feed…</div>
				{:else if loadError}
					<div class="flex flex-wrap items-center justify-between gap-3 rounded-xs border border-danger-border bg-danger-bg px-3 py-3 text-caption text-danger">
						<span>Could not load feed ({loadError}).</span>
						<Button variant="secondary" label="Retry" onclick={() => loadPreview(previewFormat)} />
					</div>
				{:else}
					<pre class="max-h-96 overflow-auto rounded-xs border border-border bg-bg p-3 font-mono text-caption leading-relaxed whitespace-pre-wrap text-text"><code>{previewText}</code></pre>
				{/if}
			</div>
		</div>
	</Section>
</div>
