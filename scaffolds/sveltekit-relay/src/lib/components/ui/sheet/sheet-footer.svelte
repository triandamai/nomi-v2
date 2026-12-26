<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.ts';

	let { ref = $bindable(null), class: className, children, ...restProps }: WithElementRef<HTMLAttributes<HTMLDivElement>> = $props();
</script>

<div bind:this={ref} data-slot="sheet-footer" class={cn('sticky bottom-0 mt-auto flex flex-col gap-2 bg-background p-6 pt-0', className)} {...restProps}>
	{@render children?.()}
</div>
