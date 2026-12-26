<script lang="ts">
	import type { HTMLOlAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils.ts';

	type Bar = { label: string; value: number; says: string };

	let { bars, label, class: className, ...rest }: HTMLOlAttributes & { bars: Bar[]; label: string } = $props();

	const highest = $derived(Math.max(0, ...bars.map((bar) => bar.value)));
	const width = (value: number) => (highest > 0 ? (Math.max(0, value) / highest) * 100 : 0);
</script>

<ol data-slot="top-bars" aria-label={label} class={cn('flex flex-col gap-4', className)} {...rest}>
	{#each bars as bar, at (at)}
		<li class="flex flex-col gap-2">
			<div class="flex items-baseline justify-between gap-4">
				<span class="min-w-0 flex-1 font-medium">{bar.label}</span>
				<span class="shrink-0 font-semibold whitespace-nowrap tabular-nums">{bar.says}</span>
			</div>
			<div class="h-2.5 rounded-sm bg-muted">
				<div class="h-full rounded-sm bg-primary" style:width="{width(bar.value)}%"></div>
			</div>
		</li>
	{/each}
</ol>
