<script lang="ts">
	import Icon from '../foundations/Icon.svelte';
	import type { MenuItem } from './MenuPanel.svelte';

	type Props = { item: MenuItem; wide?: boolean; onpick?: (item: MenuItem) => void };
	let { item, wide = false, onpick }: Props = $props();
</script>

<button
	type="button"
	role="menuitem"
	tabindex="-1"
	data-hover={item.hover || undefined}
	onclick={() => onpick?.(item)}
	class={[
		'flex w-full cursor-pointer items-center rounded-sm px-2.5 text-start text-ui outline-none select-none hover:bg-surface-hover focus-visible:bg-surface-hover data-hover:bg-surface-hover pointer-coarse:min-h-11',
		wide ? 'h-9 gap-2.5' : 'h-8.5 gap-2',
		item.danger ? 'text-danger' : 'text-text',
	]}
>
	{#if item.icon}<span class={['inline-flex shrink-0', item.danger ? 'text-danger' : 'text-text-2']}><Icon icon={item.icon} size={14} /></span>{/if}
	<span class="min-w-0 flex-1 truncate">{item.label}</span>
	{#if item.meta}<span class="text-micro text-text-3">{item.meta}</span>{/if}
	{#if item.shortcut}<span class="text-micro text-text-3 tabular-nums">{item.shortcut}</span>{/if}
</button>
