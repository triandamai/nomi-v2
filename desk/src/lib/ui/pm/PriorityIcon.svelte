<script lang="ts">
	import type { IssuePriority } from '$lib/domain/types';

	let { priority, size = 14 }: { priority: IssuePriority; size?: number } = $props();
</script>

{#if priority === 'urgent'}
	<span class="inline-flex size-3.5 shrink-0 items-center justify-center rounded-[3px] bg-danger text-[9px] font-bold leading-none text-bg" title="Urgent">!</span>
{:else if priority === 'none'}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-text-3/60" aria-hidden="true">
		<path d="M3.5 8h9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-dasharray="2 2" />
	</svg>
{:else}
	{@const bars = priority === 'high' ? 3 : priority === 'medium' ? 2 : 1}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-text-2" aria-hidden="true">
		<rect x="2.5" y="10" width="2.2" height="3.5" rx="0.6" fill="currentColor" opacity={bars >= 1 ? 1 : 0.25} />
		<rect x="6.9" y="6.8" width="2.2" height="6.7" rx="0.6" fill="currentColor" opacity={bars >= 2 ? 1 : 0.25} />
		<rect x="11.3" y="3.5" width="2.2" height="10" rx="0.6" fill="currentColor" opacity={bars >= 3 ? 1 : 0.25} />
	</svg>
{/if}
