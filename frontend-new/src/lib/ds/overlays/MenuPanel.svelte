<script lang="ts" module>
	import type { Component } from 'svelte';
	import type { LucideProps } from '@lucide/svelte';

	export type MenuItem = { label: string; icon?: Component<LucideProps>; shortcut?: string; meta?: string; danger?: boolean; hover?: boolean; onselect?: () => void };
	export type MenuEntry = MenuItem | 'divider' | { group: string };
</script>

<script lang="ts">
	import MenuRow from './MenuRow.svelte';

	type Props = {
		items: MenuEntry[];
		title?: string;
		footer?: string;
		wide?: boolean;
		width?: 260;
		id?: string;
		element?: HTMLElement;
		onpick?: (item: MenuItem) => void;
		[attribute: string]: unknown;
	};
	let { items, title, footer, wide = false, width, id, element = $bindable(), onpick, ...rest }: Props = $props();

	const sections = $derived.by(() => {
		const out: { label?: string; entries: (MenuItem | 'divider')[] }[] = [{ entries: [] }];
		for (const entry of items) {
			if (typeof entry === 'object' && 'group' in entry) out.push({ label: entry.group, entries: [] });
			else out[out.length - 1].entries.push(entry);
		}
		return out.filter((section) => section.label || section.entries.length > 0);
	});
</script>

{#snippet row(entry: MenuItem | 'divider')}
	{#if entry === 'divider'}
		<hr class="my-1 border-border-subtle" />
	{:else}
		<span class={wide ? 'contents' : 'w-56'}><MenuRow item={entry} {wide} {onpick} /></span>
	{/if}
{/snippet}

<div
	bind:this={element}
	{id}
	role="menu"
	tabindex="-1"
	{...rest}
	class={['flex flex-col gap-0.5 rounded-md bg-surface p-1.5 text-text shadow-popover', width === 260 ? 'w-65' : wide ? 'w-72' : 'w-60', rest.class as string | undefined]}
>
	{#if title}<p class="m-0 px-2.5 pt-1 pb-1 text-micro font-medium text-text-3">{title}</p>{/if}
	{#each sections as section, at (at)}
		{#if section.label}
			<div role="group" aria-labelledby="{id}-group-{at}" class="flex flex-col gap-0.5">
				<p id="{id}-group-{at}" role="presentation" class="m-0 px-2.5 pt-2 pb-1 text-micro font-medium text-text-3">{section.label}</p>
				{#each section.entries as entry, index (index)}{@render row(entry)}{/each}
			</div>
		{:else}
			{#each section.entries as entry, index (index)}{@render row(entry)}{/each}
		{/if}
	{/each}
	{#if footer}
		<hr class="my-1 border-border-subtle" />
		<p class="m-0 px-2.5 py-1.5 text-micro text-text-3">{footer}</p>
	{/if}
</div>
