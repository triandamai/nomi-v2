<script lang="ts">
	import type { Snippet } from 'svelte';

	// Design System / Sora Studio → Deck & video → Studio / Header (lvB7p): what's open in the Studio,
	// over its view. Surface with a stroke under it, 10/16 in (9 at the foot, for the stroke): the
	// title (ui, semibold) over its line (caption, text-2), then the actions at the end, 10 apart
	// (Present, Export and Approve for a deck; Export MP4 and Approve for a video).
	type Props = { title: string; sub: string; actions?: Snippet };
	let { title, sub, actions }: Props = $props();
</script>

<header class="flex items-center gap-2.5 border-b border-border bg-surface px-4 pt-2.5 pb-2.25">
	<div class="flex min-w-0 flex-1 flex-col gap-px">
		<h1 class="truncate text-ui font-semibold text-text">{title}</h1>
		<p class="truncate text-caption text-text-2">{sub}</p>
	</div>
	{#if actions}<div class="flex shrink-0 items-center gap-2.5">{@render actions()}</div>{/if}
</header>
