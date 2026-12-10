<script lang="ts">
	import type { Component } from 'svelte';
	import type { LucideProps } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';

	type Props = {
		label: string;
		tone?: 'neutral' | 'accent' | 'warning' | 'danger';
		icon?: Component<LucideProps>;
		dot?: boolean;
		class?: string;
	};
	let { label, tone = 'neutral', icon, dot = false, class: className }: Props = $props();
</script>

<span
	class={[
		'inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-micro font-medium whitespace-nowrap select-none',
		tone === 'neutral' && 'bg-surface-2 text-text-2',
		tone === 'accent' && 'bg-accent-bg text-accent',
		tone === 'warning' && 'bg-warning-bg text-warning',
		tone === 'danger' && 'bg-danger-bg text-danger',
		className,
	]}
>
	{#if icon}
		<Icon {icon} size={12} />
	{:else if dot}
		<span
			aria-hidden="true"
			class={[
				'size-1.5 shrink-0 rounded-full',
				tone === 'neutral' && 'bg-text-3',
				tone === 'accent' && 'bg-accent',
				tone === 'warning' && 'bg-warning',
				tone === 'danger' && 'bg-danger',
			]}
		></span>
	{/if}
	<span>{label}</span>
</span>
