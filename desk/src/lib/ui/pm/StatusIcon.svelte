<script lang="ts">
	import type { IssueStatus } from '$lib/domain/types';

	let { status, size = 14 }: { status: IssueStatus; size?: number } = $props();
</script>

{#if status === 'idea'}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-text-3" aria-hidden="true">
		<circle cx="8" cy="8" r="5.75" stroke="currentColor" stroke-width="1.5" stroke-dasharray="2.2 2.2" />
	</svg>
{:else if status === 'todo'}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-text-2" aria-hidden="true">
		<circle cx="8" cy="8" r="5.75" stroke="currentColor" stroke-width="1.5" />
	</svg>
{:else if status === 'in_progress'}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-warning" aria-hidden="true">
		<circle cx="8" cy="8" r="5.75" stroke="currentColor" stroke-width="1.5" />
		<path d="M8 2.25A5.75 5.75 0 0 1 8 13.75Z" fill="currentColor" />
	</svg>
{:else if status === 'review'}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-crew-iris" aria-hidden="true">
		<circle cx="8" cy="8" r="5.75" stroke="currentColor" stroke-width="1.5" />
		<circle cx="8" cy="8" r="2.6" fill="currentColor" />
	</svg>
{:else if status === 'blocked'}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-danger" aria-hidden="true">
		<circle cx="8" cy="8" r="5.75" stroke="currentColor" stroke-width="1.5" />
		<path d="M5.25 8h5.5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
	</svg>
{:else}
	<svg width={size} height={size} viewBox="0 0 16 16" fill="none" class="shrink-0 text-accent" aria-hidden="true">
		<circle cx="8" cy="8" r="6.25" fill="currentColor" />
		<path d="M5.2 8.2L7.1 10.1L10.9 6.1" stroke="var(--nm-accent-ink, #090b0a)" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
	</svg>
{/if}
