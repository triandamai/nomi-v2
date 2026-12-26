<script lang="ts">
	import type { HTMLOlAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils.ts';

	type Bar = { label: string; value: number; says: string };

	const MOST_LABELS = 8;

	let { bars, label, class: className, ...rest }: HTMLOlAttributes & { bars: Bar[]; label: string } = $props();

	const highest = $derived(Math.max(0, ...bars.map((bar) => bar.value)));
	const peak = $derived(highest > 0 ? bars.findIndex((bar) => bar.value === highest) : -1);
	const step = $derived(Math.ceil(bars.length / MOST_LABELS));
	const height = (value: number) => (highest > 0 ? (Math.max(0, value) / highest) * 100 : 0);
	const above = (at: number) => {
		const slot = 100 / bars.length;
		return `calc(clamp(2.75rem, ${(at + 0.5) * slot}cqw, 100cqw - 2.75rem) - ${at * slot}cqw)`;
	};
</script>

<ol data-slot="time-bars" aria-label={label} class={cn('group/bars @container flex min-h-52 w-full flex-1 items-stretch pt-7', className)} {...rest}>
	{#each bars as bar, at (at)}
		<li class="group/bar flex min-w-0 flex-1 flex-col-reverse">
			<span class={cn('flex h-7 items-end justify-center text-xs whitespace-nowrap text-muted-foreground tabular-nums', at % step !== 0 && 'opacity-0')}>{bar.label}</span>
			<div class="relative flex-1 border-b">
				<div class="absolute inset-x-0 bottom-0 mx-auto w-7/10 max-w-14 rounded-t-sm bg-primary transition-opacity group-hover/bars:opacity-40 group-hover/bar:opacity-100!" style:height="{height(bar.value)}%"></div>
				<span
					class={cn('pointer-events-none absolute z-10 -translate-x-1/2 pb-1.5 text-sm font-semibold whitespace-nowrap tabular-nums group-hover/bars:opacity-0 group-hover/bar:opacity-100!', at !== peak && 'opacity-0')}
					style:bottom="{height(bar.value)}%"
					style:left={above(at)}>{bar.says}</span>
			</div>
		</li>
	{/each}
</ol>
