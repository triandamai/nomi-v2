<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import { ChevronRight } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		note?: string;
		place: Attachment<HTMLElement>;
		onopen: () => void;
	};

	let { note, place, onopen }: Props = $props();
</script>

<button type="button" class="peek" onclick={onopen}>
	<span class="peek-app" {@attach place}></span>
	<span class="peek-words">
		<span class="peek-title">{m.peek_open()}</span>
		{#if note}<span class="peek-note">{note}</span>{/if}
	</span>
	<Icon icon={ChevronRight} size={16} />
</button>

<style>
	.peek {
		display: flex;
		width: calc(100% - 32px);
		min-width: 0;
		align-items: center;
		gap: 12px;
		margin: 0 16px 8px;
		padding: 6px 12px 6px 6px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text-3);
		text-align: start;
		cursor: pointer;
		transition: scale var(--nv-dur-fast) var(--nv-ease-out);
	}

	.peek:active {
		scale: 0.98;
	}

	.peek:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.peek > :global(svg) {
		flex-shrink: 0;
	}

	.peek-app {
		width: 88px;
		height: 56px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		box-shadow: 0 0 0 1px var(--nv-border);
	}

	.peek-words {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.peek-title {
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
	}

	.peek-note {
		overflow: hidden;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	:global([data-short-viewport]) .peek {
		display: none;
	}

	@media (prefers-reduced-motion: reduce) {
		.peek {
			transition: none;
		}
	}
</style>
