<script lang="ts">
	import type { Component } from 'svelte';
	import { Check, CircleAlert, Info, X, type LucideProps } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';

	type Props = {
		kind: 'success' | 'error' | 'info';
		title: string;
		detail?: string;
		icon?: Component<LucideProps>;
		action?: { label: string; onclick: () => void };
		ondismiss?: () => void;
	};
	let { kind, title, detail, icon, action, ondismiss }: Props = $props();

	const glyph = $derived(icon ?? (kind === 'success' ? Check : kind === 'error' ? CircleAlert : Info));
</script>

<div
	role={kind === 'error' ? 'alert' : 'status'}
	class="flex w-full items-start gap-3 rounded-lg bg-surface px-4 py-3.5 text-text shadow-popover"
>
	<span class={['inline-flex pt-0.5', kind === 'success' && 'text-accent', kind === 'error' && 'text-danger', kind === 'info' && 'text-text-2']}><Icon icon={glyph} /></span>
	<span class="flex min-w-0 flex-1 flex-col gap-0.5">
		<span class="text-ui font-medium text-text">{title}</span>
		{#if detail}<span class="text-caption wrap-anywhere text-text-2">{detail}</span>{/if}
	</span>
	{#if action}
		<button type="button" onclick={action.onclick} class="cursor-pointer rounded-xs text-ui font-medium text-text-2 outline-offset-2 transition-press hover:text-text">{action.label}</button>
	{/if}
	{#if ondismiss}
		<button type="button" aria-label={m.toast_dismiss()} onclick={ondismiss} class="-m-0.5 inline-flex cursor-pointer rounded-sm p-1 text-text-3 outline-offset-2 transition-press hover:bg-surface-2 hover:text-text active:scale-95">
			<Icon icon={X} size={14} />
		</button>
	{/if}
</div>
