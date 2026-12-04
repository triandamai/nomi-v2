<script lang="ts">
	import { ExternalLink, FolderOpen, Plus, Search } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDate } from '$lib/domain/dates';
	import { hasStats, postState, statsDue } from '$lib/domain/schedule';
	import { PLATFORMS } from '$lib/domain/types';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import { openPost } from '$lib/ui/client.svelte';
	import { compact, isTbd, memberName, STATE_TEXT, STATE_TONE } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	let q = $state('');
	let status = $state('all');
	let platform = $state('all');
	let who = $state('all');

	const rows = $derived(
		ws.posts
			.filter((p) => {
				const st = postState(p, ws.today);
				return (
					(status === 'all' || st === status) &&
					(platform === 'all' || p.platform === platform) &&
					(who === 'all' || (who === 'nomi' ? p.account === 'nomi' : String(p.ownerId) === who)) &&
					(!q || [p.title, p.caption, p.pillar, memberName(ws, p.ownerId)].join(' ').toLowerCase().includes(q.toLowerCase()))
				);
			})
			.sort((a, b) => (b.date ?? '').localeCompare(a.date ?? '') || b.time.localeCompare(a.time)),
	);
	const sel = 'h-8 rounded-sm border border-border-strong bg-surface px-2 text-ui outline-none focus:border-accent';
</script>

<PageHeader title="Posts" sub="Every piece of content: its Drive file, its live link and how it did.">
	{#snippet actions()}<Button label="Add post" iconStart={Plus} onclick={() => openPost(null, { ownerId: data.user.memberId })} />{/snippet}
</PageHeader>

<div class="mb-4 flex flex-wrap items-center gap-2">
	<label class="flex h-8 min-w-48 flex-1 items-center gap-2 rounded-sm border border-border-strong bg-surface px-2 focus-within:border-accent">
		<Search size={14} strokeWidth={1.5} class="text-text-3" />
		<span class="sr-only">Search posts</span>
		<input bind:value={q} placeholder="Search titles, captions, people" class="min-w-0 flex-1 bg-transparent text-ui outline-none placeholder:text-text-3" />
	</label>
	<select bind:value={status} aria-label="Status" class={sel}><option value="all">All statuses</option><option value="scheduled">Scheduled</option><option value="posted">Posted</option><option value="draft">Draft</option><option value="missed">Not posted yet</option></select>
	<select bind:value={platform} aria-label="Platform" class={sel}><option value="all">All platforms</option>{#each PLATFORMS as p (p)}<option>{p}</option>{/each}</select>
	<select bind:value={who} aria-label="Account" class={sel}><option value="all">Everyone</option><option value="nomi">@nomibuild</option>{#each ws.members as m (m.id)}<option value={String(m.id)}>{m.name}</option>{/each}</select>
</div>

{#if !ws.posts.length}
	<div class="rounded-md border border-border bg-surface px-6 py-12 text-center">
		<p class="text-ui font-medium">No posts yet</p>
		<p class="mt-1 text-caption text-text-2">Add each video or post with its Google Drive file. Mark it posted with the live link, then add its stats.</p>
	</div>
{:else}
	<div class="overflow-x-auto rounded-md border border-border bg-surface">
		<table class="w-full min-w-190 text-ui">
			<thead>
				<tr class="text-left font-mono text-label tracking-label text-text-3 uppercase">
					<th class="px-3 py-2 font-normal">Date</th><th class="px-3 py-2 font-normal">Post</th><th class="px-3 py-2 font-normal">Account</th><th class="px-3 py-2 font-normal">Status</th><th class="px-3 py-2 font-normal">Files</th><th class="px-3 py-2 text-right font-normal">Views</th>
				</tr>
			</thead>
			<tbody>
				{#each rows as p (p.id)}
					{@const st = postState(p, ws.today)}
					<tr class="cursor-pointer border-t border-border hover:bg-surface-2" onclick={() => openPost(p)}>
						<td class="px-3 py-2.5 font-mono text-caption whitespace-nowrap text-text-2">{fmtDate(p.date) || '—'}<span class="text-text-3"> {p.time}</span></td>
						<td class="max-w-80 px-3 py-2.5">
							<button type="button" class={['block max-w-full truncate text-left', isTbd(p) ? 'text-text-3 italic' : 'font-medium']} onclick={(e) => { e.stopPropagation(); openPost(p); }}>{isTbd(p) ? '@nomibuild slot — topic not set' : p.title}</button>
							<span class="text-caption text-text-3">{p.platform} · {p.format}{p.pillar ? ` · ${p.pillar}` : ''}</span>
						</td>
						<td class="px-3 py-2.5 text-caption"><Person name={memberName(ws, p.ownerId)} nomi={p.account === 'nomi'} /></td>
						<td class="px-3 py-2.5"><Pill tone={STATE_TONE[st]} label={STATE_TEXT[st]} /></td>
						<td class="px-3 py-2.5">
							<span class="flex gap-3 text-caption">
								{#if p.driveUrl}<a href={p.driveUrl} target="_blank" rel="noopener" onclick={(e) => e.stopPropagation()} class="inline-flex items-center gap-1 text-text-2 hover:text-text"><FolderOpen size={13} strokeWidth={1.5} />Drive</a>{/if}
								{#if p.postUrl}<a href={p.postUrl} target="_blank" rel="noopener" onclick={(e) => e.stopPropagation()} class="inline-flex items-center gap-1 text-text-2 hover:text-text"><ExternalLink size={13} strokeWidth={1.5} />Live</a>{/if}
								{#if !p.driveUrl && !p.postUrl}<span class="text-text-3">—</span>{/if}
							</span>
						</td>
						<td class="px-3 py-2.5 text-right font-mono">{#if hasStats(p)}{compact(p.stats?.views)}{:else if statsDue(p, ws.today)}<Pill tone="warn" label="Add stats" />{:else}<span class="text-text-3">—</span>{/if}</td>
					</tr>
				{:else}
					<tr><td colspan="6" class="px-3 py-10 text-center text-caption text-text-3">Nothing matches these filters.</td></tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p class="mt-2 text-caption text-text-3">{rows.length} of {ws.posts.length}</p>
{/if}
