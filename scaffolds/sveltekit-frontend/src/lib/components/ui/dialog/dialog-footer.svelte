<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.ts';

	let { ref = $bindable(null), class: className, children, ...restProps }: WithElementRef<HTMLAttributes<HTMLDivElement>> = $props();
</script>

<div bind:this={ref} data-slot="dialog-footer" class={cn('sticky bottom-0 -mt-4 flex flex-col-reverse gap-2 bg-background pt-4 shadow-[0_1.5rem_0_var(--background)] sm:flex-row sm:justify-end', className)} {...restProps}>
	{@render children?.()}
</div>
