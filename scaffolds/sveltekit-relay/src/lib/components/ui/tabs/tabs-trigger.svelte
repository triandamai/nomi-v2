<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.ts';

	const WHEN_CHOSEN = {
		'bg-background': 'data-[state=active]:bg-background',
		'text-foreground': 'data-[state=active]:text-foreground',
		'shadow-xs': 'data-[state=active]:shadow-xs'
	};

	let { ref = $bindable(null), class: className, ...restProps }: TabsPrimitive.TriggerProps = $props();

	const kept = $derived(cn(Object.keys(WHEN_CHOSEN), className).split(' '));
	const whenChosen = $derived(Object.entries(WHEN_CHOSEN).map(([look, chosen]) => kept.includes(look) && chosen));
</script>

<TabsPrimitive.Trigger
	bind:ref
	data-slot="tabs-trigger"
	class={cn(
		'inline-flex flex-1 items-center justify-center gap-1.5 whitespace-nowrap rounded-md px-2.5 py-1 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50',
		whenChosen,
		className
	)}
	{...restProps}
/>
