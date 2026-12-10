<script lang="ts">
	import Mascot from '../agents/Mascot.svelte';
	import type { CrewId } from '../agents/crew';

	let { agent, name, meta }: { agent: CrewId; name: string; meta?: string } = $props();
</script>

<span class="inline-flex items-center gap-2">
	<Mascot {agent} size={20} live />
	<span class="text-ui font-medium text-text">{name}</span>
	{#if meta}<span class="text-caption text-text-3 tabular-nums">{meta}</span>{/if}
</span>
