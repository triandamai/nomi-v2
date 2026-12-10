<script lang="ts">
	import Mascot from '../agents/Mascot.svelte';
	import type { CrewId } from '../agents/crew';

	type Props = { kind: 'live' | 'ready' | 'idle' | 'failed' | 'attention' | 'working'; label: string; agent?: CrewId; small?: boolean };
	let { kind, label, agent, small = false }: Props = $props();
</script>

<span class="inline-flex items-center gap-1.5">
	{#if kind === 'working' && agent}
		<Mascot {agent} size={20} />
	{:else}
		<span
			data-dot
			class={[
				'size-1.5 shrink-0 rounded-full',
				(kind === 'live' || kind === 'ready') && 'bg-accent',
				kind === 'idle' && 'bg-text-3',
				kind === 'failed' && 'bg-danger',
				kind === 'attention' && 'bg-warning',
			]}
		></span>
	{/if}
	<span
		class={[
			small ? 'text-micro' : 'text-caption',
			(kind === 'live' || kind === 'working') && 'font-medium text-text',
			kind === 'ready' && 'text-text-2',
			kind === 'idle' && 'text-text-3',
			kind === 'failed' && 'font-medium text-danger',
			kind === 'attention' && 'font-medium text-warning',
		]}>{label}</span
	>
</span>
