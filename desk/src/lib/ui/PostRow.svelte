<script lang="ts">
	import { page } from '$app/state';
	import { fmtDate } from '$lib/domain/dates';
	import { postState } from '$lib/domain/schedule';
	import { PLATFORM_SHORT, type Post } from '$lib/domain/types';
	import Person from './Person.svelte';
	import Pill from './Pill.svelte';
	import { openPost } from './client.svelte';
	import { isTbd, memberName, STATE_TEXT, STATE_TONE, type Workspace } from './ws';

	let { post, showDate = true }: { post: Post; showDate?: boolean } = $props();
	const ws = $derived(page.data.ws as Workspace);
	const st = $derived(postState(post, ws.today));
</script>

<button type="button" onclick={() => openPost(post)} class="grid w-full grid-cols-[minmax(0,1fr)_auto] items-center gap-3 border-t border-border px-3 py-2.5 text-left text-ui first:border-t-0 hover:bg-surface-2 sm:grid-cols-[84px_minmax(0,1fr)_minmax(0,160px)_auto]">
	{#if showDate}<span class="font-mono text-caption whitespace-nowrap text-text-3 max-sm:hidden">{post.date === ws.today ? 'Today' : fmtDate(post.date, { weekday: 'short', day: 'numeric' })}{post.time ? ` ${post.time}` : ''}</span>{:else}<span class="max-sm:hidden"></span>{/if}
	<span class="flex min-w-0 items-center gap-2">
		<span class="w-5 shrink-0 font-mono text-label text-text-3">{PLATFORM_SHORT[post.platform] ?? '?'}</span>
		<span class={['truncate', isTbd(post) ? 'text-text-3 italic' : 'text-text']}>{isTbd(post) ? 'Topic not set yet' : post.title}</span>
	</span>
	<span class="min-w-0 text-caption max-sm:hidden"><Person name={memberName(ws, post.ownerId)} nomi={post.account === 'nomi'} /></span>
	<Pill tone={STATE_TONE[st]} label={STATE_TEXT[st]} />
</button>
