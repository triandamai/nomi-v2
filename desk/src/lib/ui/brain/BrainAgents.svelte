<script lang="ts">
	import { Copy, ExternalLink, RefreshCw } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { AGENT_BRIEFS, AGENT_HARNESS_STEPS } from '$lib/domain/brain';
	import { toast } from '$lib/ui/client.svelte';

	let { origin, hasBearerToken, wikiCount = 0 }: { origin: string; hasBearerToken: boolean; wikiCount?: number } = $props();

	let selectedBriefId = $state(AGENT_BRIEFS[0].id);
	let previewFormat = $state<'llms' | 'full' | 'json' | 'wiki'>('llms');
	let previewText = $state('');
	let loading = $state(false);
	let loadError = $state('');

	const BRIEF_LABELS: Record<string, string> = {
		master: 'Master brief',
		fullstack: 'Full-Stack',
		'design-engineer': 'Design Engineer',
		'cpo-product': 'CPO / Product',
	};
	const BRIEF_OPTIONS = AGENT_BRIEFS.map((b) => ({ value: b.id, label: BRIEF_LABELS[b.id] ?? b.id }));
	const selectedBrief = $derived(AGENT_BRIEFS.find((b) => b.id === selectedBriefId) ?? AGENT_BRIEFS[0]);

	const ENDPOINTS = $derived([
		{ id: 'llms' as const, label: 'llms.txt', path: '/api/brain/llms.txt', detail: 'Compact agent index and mandatory rules.' },
		{ id: 'full' as const, label: 'llms-full.txt', path: '/api/brain/llms-full.txt', detail: `Full verified context + ${wikiCount} live Wiki chapters.` },
		{ id: 'json' as const, label: 'context.json', path: '/api/brain/context.json', detail: 'Structured JSON for subagent pipelines.' },
		{ id: 'wiki' as const, label: 'wiki/export.md', path: '/api/wiki/export.md', detail: `Complete Team Wiki (${wikiCount} chapters) in Markdown.` },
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

	async function loadPreview(kind: 'llms' | 'full' | 'json' | 'wiki') {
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

<div class="flex flex-col gap-12">
	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Agent harness setup</h2>
			<p class="text-ui text-text-3">Four rules to boot any AI agent cleanly on Nomi.</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each AGENT_HARNESS_STEPS as item (item.step)}
				<li class="flex items-start gap-4 px-4 py-3.5">
					<span class="mt-0.5 font-mono text-label text-text tabular-nums">0{item.step}</span>
					<div class="min-w-0 flex-1">
						<h3 class="text-ui font-medium text-text">{item.title}</h3>
						<p class="mt-0.5 text-caption leading-normal text-text-2">{item.detail}</p>
					</div>
				</li>
			{/each}
		</ol>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<div>
				<h2 class="text-heading font-medium text-text">Role-scoped starter briefs</h2>
				<p class="text-ui text-text-3">Copy straight into Antigravity, Claude Code, Cursor, Codex, or subagents.</p>
			</div>
			<Button variant="primary" label="Copy brief" iconStart={Copy} onclick={() => copyText(selectedBrief.prompt, 'Agent brief copied')} />
		</div>
		<div class="flex min-w-0 flex-col gap-3 rounded-md border border-border bg-surface p-4">
			<div class="max-w-full overflow-x-auto pb-0.5">
				<FilterTabs label="Agent brief role" options={BRIEF_OPTIONS} bind:value={selectedBriefId} />
			</div>
			<div class="flex flex-col gap-0.5">
				<div class="text-ui font-medium text-text">{selectedBrief.role}</div>
				<p class="text-caption text-text-3">{selectedBrief.whenToUse}</p>
			</div>
			<pre class="max-h-80 overflow-auto rounded-sm border border-border bg-bg p-3.5 font-mono text-caption leading-code whitespace-pre-wrap text-text"><code>{selectedBrief.prompt}</code></pre>
		</div>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<div>
				<h2 class="text-heading font-medium text-text">Machine-readable endpoints</h2>
				<p class="text-ui text-text-3">Guarded by Desk session auth or Authorization: Bearer DESK_BRAIN_TOKEN.</p>
			</div>
			<span class="font-mono text-label uppercase {hasBearerToken ? 'text-accent' : 'text-text-3'}">
				{hasBearerToken ? 'Bearer token active' : 'Session auth only'}
			</span>
		</div>

		<div class="grid gap-2.5 sm:grid-cols-2">
			{#each ENDPOINTS as ep (ep.id)}
				<div
					class={[
						'flex flex-col gap-2 rounded-md border px-4 py-3.5 transition-colors',
						previewFormat === ep.id ? 'border-border-strong bg-surface' : 'border-border hover:border-border-strong hover:bg-surface',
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

		<div class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex items-center justify-between gap-2 border-b border-border px-3.5 py-2">
				<span class="font-mono text-label tracking-label text-text-3 uppercase">Headless agent fetch</span>
				<button
					type="button"
					onclick={() => copyText(curlCommand, 'curl command copied')}
					class="inline-flex items-center gap-1 rounded-xs px-1.5 py-0.5 font-mono text-label text-text-3 hover:bg-surface-2 hover:text-text"
				>
					<Copy size={12} strokeWidth={1.5} /> Copy curl
				</button>
			</div>
			<pre class="overflow-x-auto bg-bg px-3.5 py-2.5 font-mono text-caption text-text"><code>{curlCommand}</code></pre>
		</div>

		<div class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border px-3.5 py-2">
				<span class="font-mono text-label tracking-label text-text-3 uppercase">Live preview · {previewFormat}</span>
				<div class="flex items-center gap-1.5">
					{#if previewText}
						<Button variant="ghost" label="Copy output" iconStart={Copy} onclick={() => copyText(previewText, 'Live context copied')} />
					{/if}
					<Button variant="ghost" label="Refresh" iconStart={RefreshCw} onclick={() => loadPreview(previewFormat)} />
				</div>
			</div>
			{#if loading}
				<div class="bg-bg px-4 py-6 font-mono text-caption text-text-3">Loading live context feed…</div>
			{:else if loadError}
				<div class="flex flex-wrap items-center justify-between gap-3 bg-danger-bg px-4 py-3 text-caption text-danger">
					<span>Could not load feed ({loadError}).</span>
					<Button variant="secondary" label="Retry" onclick={() => loadPreview(previewFormat)} />
				</div>
			{:else}
				<pre class="max-h-96 overflow-auto bg-bg p-4 font-mono text-caption leading-code whitespace-pre-wrap text-text"><code>{previewText}</code></pre>
			{/if}
		</div>
	</section>
</div>
