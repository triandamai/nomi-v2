<script lang="ts">
	import type { Component } from 'svelte';
	import type { LucideProps } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';
	import { rowStyle } from './rowStyle';

	type Props = { href: string; icon: Component<LucideProps>; label: string; count?: number | string; active?: boolean };
	let { href, icon, label, count, active = false }: Props = $props();

	const style = rowStyle();
</script>

<a
	{href}
	aria-current={active ? 'page' : undefined}
	class={[
		'flex h-9 w-full items-center rounded-sm text-ui outline-offset-1 select-none pointer-coarse:min-h-11',
		style.dense ? 'gap-2.5 px-2.5' : 'gap-3 px-3',
		active ? 'bg-surface font-medium text-text shadow-card' : 'text-text-2 hover:bg-surface-hover hover:text-text',
	]}
>
	<span class={['inline-flex shrink-0', active && 'text-text', !active && style.icon === 'text-2' && 'text-text-2', !active && style.icon === 'text-3' && 'text-text-3']}><Icon {icon} /></span>
	<span class="min-w-0 flex-1 truncate">{label}</span>
	{#if count !== undefined}<span class="text-micro font-normal text-text-3 tabular-nums">{count}</span>{/if}
</a>
