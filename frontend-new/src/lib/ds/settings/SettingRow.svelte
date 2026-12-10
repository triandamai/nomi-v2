<script lang="ts">
	import type { Component, Snippet } from 'svelte';
	import type { LucideProps } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';

	type Props = { title: string; description?: string; mono?: boolean; danger?: boolean; icon?: Component<LucideProps>; control?: Snippet };
	let { title, description, mono = false, danger = false, icon, control }: Props = $props();
</script>

<div class={['flex items-center border-b border-border-subtle px-4 py-3.5 last:border-b-0', icon ? 'gap-3' : 'gap-4']}>
	{#if icon}<span class="inline-flex shrink-0 text-text-2"><Icon {icon} /></span>{/if}
	<div class="flex min-w-0 flex-1 flex-col gap-0.5">
		<span class={['text-ui font-medium', danger ? 'text-danger' : 'text-text']}>{title}</span>
		{#if description}<span class={['text-text-3', mono ? 'font-mono text-micro break-words' : 'text-caption text-pretty']}>{description}</span>{/if}
	</div>
	{#if control}<div class="flex shrink-0 items-center gap-2">{@render control()}</div>{/if}
</div>
