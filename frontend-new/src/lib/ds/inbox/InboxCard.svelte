<script lang="ts">
	import type { Snippet } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import SourceTile from './SourceTile.svelte';
	import type { CrewId } from '../agents/crew';

	type Props = {
		time: string;
		agent: CrewId;
		title: string;
		tag?: string;
		caption?: string;
		unread?: boolean;
		note?: string;
		actions?: Snippet;
	};
	let { time, agent, title, tag, caption, unread = false, note, actions }: Props = $props();

	const id = $props.id();
</script>

<article aria-labelledby="{id}-title" class="flex w-full gap-3.5 rounded-lg bg-surface px-4 py-4 shadow-card transition-surface hover:shadow-card-hover">
	<span class="w-14 shrink-0 pt-0.5 text-micro text-text-3 tabular-nums">{time}</span>
	<SourceTile {agent} />
	<div class="flex min-w-0 flex-1 flex-col gap-1">
		<p class="m-0 flex min-w-0 items-center gap-2">
			<span id="{id}-title" class="min-w-0 break-words text-ui font-medium text-text">{title}</span>
			{#if tag}<span class="shrink-0 rounded-full bg-surface-subtle px-2 py-0.5 text-micro font-medium text-text-3">{tag}</span>{/if}
		</p>
		{#if caption}<p class="m-0 line-clamp-4 break-words text-caption text-pretty text-text-2">{caption}</p>{/if}
		{#if actions || note}
			<div class="flex flex-wrap items-center gap-2 pt-2">
				{@render actions?.()}
				{#if note}<span class="text-micro text-text-3 tabular-nums">{note}</span>{/if}
			</div>
		{/if}
	</div>
	{#if unread}
		<span data-unread class="mt-1.5 size-2 shrink-0 rounded-full bg-accent"><span class="sr-only">{m.inbox_unread()}</span></span>
	{/if}
</article>
