<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ratio } from '$lib/admin/waitlist';

	type Step = { key: string; label: string; count: number };
	type Props = {
		title: string;
		description: string;
		steps: Step[];
		number: (value: number) => string;
		ofPrevious: (share: number) => string;
		aside?: Snippet;
	};
	let { title, description, steps, number, ofPrevious, aside }: Props = $props();

	const first = $derived(Math.max(1, steps[0]?.count ?? 0));
</script>

<section class="flex min-w-0 flex-col gap-4 rounded-md bg-bg p-4 outline -outline-offset-1 outline-border">
	<header class="flex flex-col gap-0.5">
		<h3 class="text-ui font-medium text-text">{title}</h3>
		<p class="text-caption text-text-3">{description}</p>
	</header>
	<ol class="flex flex-col gap-3.5">
		{#each steps as step, index (step.key)}
			<li class="flex min-w-0 flex-col gap-1.5">
				<div class="flex items-baseline justify-between gap-4">
					<span class="min-w-0 truncate text-ui text-text">{step.label}</span>
					<span class="shrink-0 font-mono text-ui text-text tabular-nums">{number(step.count)}</span>
				</div>
				<div class="h-2 overflow-hidden rounded-full bg-surface-2" aria-hidden="true">
					<div class="h-full rounded-full bg-accent" style:width={`${Math.min(100, (step.count / first) * 100)}%`}></div>
				</div>
				{#if index > 0}
					<span class="text-label text-text-3">{ofPrevious(ratio(step.count, steps[index - 1].count))}</span>
				{/if}
			</li>
		{/each}
	</ol>
	{#if aside}<div class="flex flex-col gap-1 border-t border-border pt-3 text-caption text-text-2">{@render aside()}</div>{/if}
</section>
