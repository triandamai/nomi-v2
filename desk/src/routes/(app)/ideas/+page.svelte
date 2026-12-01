<script lang="ts">
	import Button from '$ds/actions/Button.svelte';
	import { addDays } from '$lib/domain/dates';
	import { PILLARS, PLATFORMS, type Idea } from '$lib/domain/types';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import { api, FieldErrors, openPost, ui } from '$lib/ui/client.svelte';
	import { memberName } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const meId = $derived(data.user.memberId);
	let text = $state('');
	let refs = $state('');
	let pillar = $state('');
	let platform = $state('');
	let errors = $state<Record<string, string>>({});
	let adding = $state(false);
	let filter = $state<'open' | 'planned' | 'archived' | 'all'>('open');
	let sort = $state<'new' | 'votes'>('new');

	const list = $derived(
		ws.ideas
			.filter((i) => filter === 'all' || i.status === filter)
			.sort((a, b) => (sort === 'votes' ? b.votes.length - a.votes.length : 0) || b.createdAt.localeCompare(a.createdAt)),
	);
	async function add(e: SubmitEvent) {
		e.preventDefault();
		adding = true;
		errors = {};
		try {
			await api('POST', '/api/ideas', { text, refs: refs.split('\n'), pillar, platform }, 'Idea added');
			text = refs = '';
		} catch (err) {
			if (err instanceof FieldErrors) errors = err.errors;
		} finally {
			adding = false;
		}
	}
	const host = (u: string) => {
		try {
			return new URL(u).hostname.replace(/^www\./, '');
		} catch {
			return u;
		}
	};
	const schedule = (i: Idea) => openPost(null, { title: i.text.split('\n')[0].slice(0, 90), caption: i.text, refs: i.refs, pillar: i.pillar, platform: i.platform || 'Instagram', ideaId: i.id, date: addDays(ws.today, 1), ownerId: meId });
	const sel = 'h-8 rounded-sm border border-border-strong bg-surface px-2 text-ui outline-none focus:border-accent';
</script>

<PageHeader title="Ideas" sub="Hooks, angles and the posts that inspired them. +1 the ones worth making." />

<form onsubmit={add} class="mb-8 flex flex-col gap-2 rounded-md border border-border bg-surface p-3 focus-within:border-border-strong">
	<label for="idea" class="sr-only">New idea</label>
	<textarea id="idea" bind:value={text} rows="2" placeholder="An idea… e.g. POV: a warung owner sees their first online order" class="w-full resize-y bg-transparent text-ui leading-normal outline-none placeholder:text-text-3" onkeydown={(e) => e.key === 'Enter' && (e.metaKey || e.ctrlKey) && (e.currentTarget.form as HTMLFormElement).requestSubmit()}></textarea>
	<label for="idea-refs" class="sr-only">Reference links</label>
	<textarea id="idea-refs" bind:value={refs} rows="1" placeholder="Reference links, one per line" class="w-full resize-y bg-transparent font-mono text-caption outline-none placeholder:text-text-3"></textarea>
	{#if errors.text || errors.refs}<p class="text-caption text-danger">{errors.text ?? errors.refs}</p>{/if}
	<div class="flex flex-wrap items-center gap-2 border-t border-border pt-2">
		<select bind:value={pillar} aria-label="Pillar" class={sel}><option value="">Pillar</option>{#each PILLARS as p (p)}<option>{p}</option>{/each}</select>
		<select bind:value={platform} aria-label="Platform" class={sel}><option value="">Any platform</option>{#each PLATFORMS as p (p)}<option>{p}</option>{/each}</select>
		<span class="flex-1"></span>
		<span class="text-caption text-text-3 max-sm:hidden">⌘↵</span>
		<Button type="submit" label="Add idea" loading={adding} disabled={adding || !text.trim()} />
	</div>
</form>

<div class="mb-4 flex flex-wrap items-center gap-2">
	{#each [['open', 'Open'], ['planned', 'Planned'], ['archived', 'Archived'], ['all', 'All']] as [k, l] (k)}
		<button type="button" aria-pressed={filter === k} onclick={() => (filter = k as 'open')} class={['h-7 rounded-sm border px-2.5 text-caption', filter === k ? 'border-text bg-text text-bg' : 'border-border text-text-2 hover:text-text']}>
			{l} <span class="font-mono opacity-70">{k === 'all' ? ws.ideas.length : ws.ideas.filter((i) => i.status === k).length}</span>
		</button>
	{/each}
	<span class="flex-1"></span>
	<select bind:value={sort} aria-label="Sort" class={sel}><option value="new">Newest</option><option value="votes">Most +1</option></select>
</div>

{#if list.length}
	<div class="columns-1 gap-3 sm:columns-2 lg:columns-3">
		{#each list as i (i.id)}
			{@const voted = meId != null && i.votes.includes(meId)}
			<article class={['mb-3 flex break-inside-avoid flex-col gap-3 rounded-md border border-border bg-surface p-3.5', i.status !== 'open' && 'opacity-70']}>
				<button type="button" onclick={() => (ui.idea = i)} class="text-left text-ui leading-normal whitespace-pre-wrap text-text hover:underline hover:decoration-border-strong">{i.text}</button>
				{#if i.refs.length}
					<div class="flex flex-col gap-1">{#each i.refs as r (r)}<a href={r} target="_blank" rel="noopener" class="truncate font-mono text-caption text-text-2 hover:text-text">↗ {host(r)}</a>{/each}</div>
				{/if}
				<div class="flex flex-wrap items-center gap-1.5">
					{#if i.pillar}<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 text-caption text-text-2">{i.pillar}</span>{/if}
					{#if i.platform}<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 text-caption text-text-2">{i.platform}</span>{/if}
					{#if i.status === 'planned'}<span class="rounded-xs bg-accent-bg px-1.5 py-0.5 text-caption text-accent">Scheduled</span>{/if}
				</div>
				<div class="flex items-center gap-2 border-t border-border pt-2.5">
					<button type="button" aria-pressed={voted} title={i.votes.map((v) => memberName(ws, v)).join(', ') || 'No +1 yet'} onclick={() => api('POST', `/api/ideas/${i.id}`)}
						class={['h-6.5 rounded-xs border px-2 font-mono text-caption', voted ? 'border-accent bg-accent-bg text-accent' : 'border-border-strong text-text-2 hover:text-text']}>+1{i.votes.length ? ` · ${i.votes.length}` : ''}</button>
					<span class="min-w-0 flex-1 text-caption"><Person name={memberName(ws, i.authorId)} /></span>
					{#if i.status === 'open'}<button type="button" onclick={() => schedule(i)} class="text-caption text-text-2 hover:text-text">Schedule →</button>{/if}
				</div>
			</article>
		{/each}
	</div>
{:else}
	<div class="rounded-md border border-dashed border-border-strong px-6 py-12 text-center">
		<p class="text-ui font-medium">{ws.ideas.length ? 'Nothing in this view' : 'The board is empty'}</p>
		<p class="mt-1 text-caption text-text-2">Write the first idea above, with links to the content that inspired it.</p>
	</div>
{/if}
