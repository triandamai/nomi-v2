<script lang="ts">
	import Mascot from '../agents/Mascot.svelte';
	import type { CrewId } from '../agents/crew';

	type Props = { agent: CrewId; label: string; route?: string; onclick?: () => void };
	let { agent, label, route, onclick }: Props = $props();
</script>

<button type="button" {onclick} class="flex w-full cursor-pointer items-center gap-3 rounded-md bg-surface px-3.5 py-3 text-start shadow-card outline-offset-2 transition-surface select-none hover:shadow-card-hover active:scale-99 pointer-coarse:min-h-11">
	<Mascot {agent} size={20} live />
	<span class="min-w-0 flex-1 text-ui font-medium text-text">{label}</span>
	{#if route}<span class="text-micro text-text-3">{route}</span>{/if}
</button>
