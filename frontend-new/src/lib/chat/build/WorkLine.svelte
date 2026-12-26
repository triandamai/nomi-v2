<script lang="ts">
	import { ChevronRight } from '@lucide/svelte';
	import type { Snippet } from 'svelte';
	import { slide } from 'svelte/transition';
	import { prefersReducedMotion } from 'svelte/motion';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import ProgressBlock from '$lib/ui/blocks/ProgressBlock.svelte';

	type Item = { text: string; state: 'done' | 'running' | 'waiting'; path?: string };
	type Props = {
		agent: CrewId;
		items: Item[];
		working: boolean;
		tookMs: number;
		onopen?: (path: string) => void;
		steps?: Snippet;
	};
	let { agent, items, working, tookMs, onopen, steps }: Props = $props();

	const FOLD_MS = 180;
	const pages = $derived(items.filter((item) => item.path));
	const counted = $derived(pages.length ? pages : items);
	const done = $derived(counted.filter((item) => item.state === 'done').length);
	const finished = $derived(items.every((item) => item.state === 'done'));

	const what = $derived.by(() => {
		const count = String(counted.length);
		if (done < counted.length) return pages.length ? m.build_pages_of({ done: String(done), count }) : m.build_steps_of({ done: String(done), count });
		if (counted.length === 1) return pages.length ? m.build_pages_one() : m.work_steps_one();
		return pages.length ? m.build_pages({ count }) : m.work_steps({ count });
	});
	const time = $derived.by(() => {
		const minutes = Math.floor(tookMs / 60_000);
		return minutes < 1 ? m.build_moment() : minutes === 1 ? m.build_minute_one() : m.build_minutes({ count: String(minutes) });
	});

	let chosen = $state<boolean | null>(null);
	const open = $derived(working || (chosen ?? !finished));

	const shown = $derived(
		items.map((item) => ({
			text: item.text,
			state: item.state === 'running' && !working ? ('waiting' as const) : item.state,
			...(item.path && item.state === 'done' && onopen && { openLabel: m.build_page_open({ name: item.text }), onopen: () => onopen(item.path!) }),
		})),
	);

	let said = $state('');
	let known: Set<string> | null = null;
	$effect(() => {
		const ready = counted.filter((item) => item.state === 'done').map((item) => item.text);
		const fresh = known ? ready.filter((name) => !known!.has(name)) : [];
		known = new Set(ready);
		if (fresh.length) said = m.build_page_done({ name: fresh.join(', ') });
	});
</script>

<div class="wl-root">
	<p class="sr-only" role="status">{said}</p>
	{#if !working}
		<button type="button" class="wl-line" aria-expanded={open} onclick={() => (chosen = !open)}>
			<span class="wl-text">{m.build_took({ what, time })}</span>
			<span class="wl-chev" data-open={open ? 'true' : undefined} aria-hidden="true"><Icon icon={ChevronRight} size={13} /></span>
		</button>
	{/if}
	{#if open}
		<div class="wl-open" transition:slide={{ duration: prefersReducedMotion.current ? 0 : FOLD_MS }}>
			<ProgressBlock kind="todo" title={m.todo_subject()} {agent} todoItems={shown} />
			{@render steps?.()}
		</div>
	{/if}
</div>

<style>
	.wl-root {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
	}

	.wl-open {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
	}

	.wl-line {
		position: relative;
		display: inline-flex;
		width: fit-content;
		max-width: 100%;
		min-height: 28px;
		align-items: center;
		gap: 5px;
		padding: 2px 6px 2px 0;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: color var(--nv-dur-fast) ease;
	}

	.wl-line::after {
		position: absolute;
		inset: -8px -4px;
		content: '';
	}

	@media (hover: hover) and (pointer: fine) {
		.wl-line:hover {
			color: var(--nv-text);
		}
	}

	.wl-text {
		min-width: 0;
		font-variant-numeric: tabular-nums;
	}

	.wl-chev {
		display: inline-flex;
		flex-shrink: 0;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.wl-chev[data-open='true'] {
		transform: rotate(90deg);
	}

	@media (prefers-reduced-motion: reduce) {
		.wl-chev {
			transition: none;
		}
	}
</style>
