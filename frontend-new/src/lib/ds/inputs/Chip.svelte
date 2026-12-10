<script lang="ts">
	import type { Component } from 'svelte';
	import { ChevronDown, type LucideProps } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';
	import Mascot from '../agents/Mascot.svelte';
	import type { CrewId } from '../agents/crew';

	type Props = {
		kind: 'model' | 'option' | 'agent' | 'provision';
		label: string;
		icon?: Component<LucideProps>;
		agent?: CrewId;
		expanded?: boolean;
		onclick?: (event: MouseEvent) => void;
	};
	let { kind, label, icon, agent, expanded, onclick }: Props = $props();
</script>

{#if kind === 'provision'}
	<span class="inline-flex h-7 items-center gap-1.5 rounded-full bg-surface-subtle px-2.5">
		{#if icon}<span class="inline-flex text-text-3"><Icon {icon} size={12} /></span>{/if}
		<span class="text-micro font-medium text-text-2">{label}</span>
	</span>
{:else}
	<button
		type="button"
		{onclick}
		aria-haspopup="menu"
		aria-expanded={expanded}
		class={[
			'inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-full bg-surface-subtle text-text-2 outline-offset-2 transition-press select-none hover:bg-surface-hover hover:text-text active:scale-98 pointer-coarse:min-h-11',
			kind === 'agent' ? 'ps-1.5 pe-2.5' : 'px-2.5',
		]}
	>
		{#if kind === 'agent' && agent}<Mascot {agent} size={20} live />{/if}
		{#if kind === 'option' && icon}<span class="inline-flex text-text-3"><Icon {icon} size={14} /></span>{/if}
		<span class={['font-medium', kind === 'agent' ? 'text-ui text-text' : 'text-caption']}>{label}</span>
		<span class="inline-flex text-text-3"><Icon icon={ChevronDown} size={12} /></span>
	</button>
{/if}
