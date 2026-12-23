<script lang="ts">
	import { untrack } from 'svelte';
	import { afterNavigate, goto, preloadData } from '$app/navigation';
	import { navigating, page as current } from '$app/state';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Wall from '$refs/components/Wall.svelte';
	import type { Columns } from '$refs/columns';
	import type { Pick } from '$refs/pick';
	import { withParam } from '$refs/search-query';
	import type { RefCard } from '$server/search';

	type Props = { refs: RefCard[]; total: number; page: number; label: string; columns: Columns; scroller?: HTMLElement; pick?: Pick };
	let { refs, total, page, label, columns, scroller, pick }: Props = $props();

	const LOAD_AHEAD = '1600px';

	let loading = $state(false);
	let stopped = $state(false);
	let isNearEnd = $state(false);

	const hasMore = $derived(refs.length < total);

	afterNavigate(() => {
		stopped = false;
	});

	async function loadMore() {
		loading = true;
		stopped = false;
		const from = current.url.href;
		const next = withParam(current.url.searchParams, 'page', String(page + 1));
		try {
			const answer = await preloadData(new URL(next, from).href);
			if (answer.type !== 'loaded' || answer.status !== 200) stopped = true;
			else if (current.url.href === from && !navigating.to) await goto(next, { replaceState: true, keepFocus: true, noScroll: true });
		} catch {
			stopped = true;
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (isNearEnd && hasMore && !loading && !stopped && !navigating.to) untrack(loadMore);
	});

	function watchEnd(end: HTMLElement) {
		const watcher = new IntersectionObserver((entries) => (isNearEnd = entries.at(-1)!.isIntersecting), { root: scroller, rootMargin: LOAD_AHEAD });
		watcher.observe(end);
		return () => {
			watcher.disconnect();
			isNearEnd = false;
		};
	}
</script>

<Wall {refs} {label} {columns} {pick} />
{#if hasMore}
	{#key refs.length}<div {@attach watchEnd}></div>{/key}
{/if}
<div class="end" role="status">
	{#if stopped}
		<p>Couldn’t load more designs.</p>
		<Button size="sm" onclick={loadMore}>Try again</Button>
	{:else if hasMore}
		<p>Loading more…</p>
	{:else}
		<p>That’s all {total.toLocaleString('en')}.</p>
	{/if}
</div>

<style>
	.end {
		display: flex;
		min-height: 88px;
		align-items: center;
		justify-content: center;
		gap: 12px;
	}

	p {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
		font-variant-numeric: tabular-nums;
	}
</style>
