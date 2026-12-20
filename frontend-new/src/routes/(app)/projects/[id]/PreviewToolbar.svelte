<script lang="ts">
	import { MessageSquare, MousePointer2, Pencil, SquareDashedMousePointer, Type } from '@lucide/svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import { TOOLBAR_MODES, mapShortcutToMode, type ToolbarMode } from './previewToolbar';

	type Props = {
		mode: ToolbarMode;
		openCommentsCount?: number;
		enabled?: boolean;
		compact?: boolean;
		onChange: (mode: ToolbarMode) => void;
	};

	let { mode, openCommentsCount = 0, enabled = true, compact = false, onChange }: Props = $props();

	const MODE_ICONS = {
		browse: MousePointer2,
		text: Type,
		select: SquareDashedMousePointer,
		draw: Pencil,
		comment: MessageSquare,
	} as const;

	function handleKeydown(event: KeyboardEvent) {
		if (!enabled) return;
		const next = mapShortcutToMode(event);
		if (!next || next === mode) return;
		event.preventDefault();
		onChange(next);
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="pt-host" data-compact={compact ? 'true' : undefined}>
	<div class="pt-bar" role="toolbar" aria-label="Preview tools">
		{#each TOOLBAR_MODES as item (item.id)}
			{@const ActiveIcon = MODE_ICONS[item.id]}
			{@const active = mode === item.id}
			<button
				type="button"
				class="pt-btn"
				data-active={active ? 'true' : undefined}
				aria-pressed={active}
				aria-label={`${item.label} (${item.shortcut})`}
				title={`${item.hint} (${item.shortcut})`}
				onclick={() => onChange(item.id)}
			>
				<ActiveIcon size={15} strokeWidth={1.9} aria-hidden="true" />
				<span class="pt-label">{item.label}</span>
				<kbd class="pt-kbd" aria-hidden="true">{item.shortcut}</kbd>
				{#if item.id === 'comment' && openCommentsCount > 0}
					<Badge tone={active ? 'neutral' : 'accent'}>{openCommentsCount}</Badge>
				{/if}
			</button>
		{/each}
	</div>
</div>

<style>
	.pt-host {
		container-type: inline-size;
		display: flex;
		justify-content: center;
		width: 100%;
		pointer-events: none;
	}

	.pt-bar {
		pointer-events: auto;
		display: inline-flex;
		align-items: center;
		gap: 2px;
		max-width: 100%;
		padding: 4px;
		border-radius: var(--nv-r-pill);
		background: color-mix(in oklab, var(--nv-elevated) 92%, transparent);
		backdrop-filter: blur(16px);
		border: 1px solid var(--nv-border-strong);
		box-shadow: var(--nv-shadow-float), var(--nv-specular);
		overflow-x: auto;
		scrollbar-width: none;
	}

	.pt-bar::-webkit-scrollbar {
		display: none;
	}

	.pt-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 32px;
		padding-inline: 10px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-pill);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: var(--nv-text-control);
		font-weight: 500;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.pt-btn[data-active='true'] {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-weight: 600;
	}

	@media (hover: hover) {
		.pt-btn:hover:not([data-active='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.pt-btn:active {
		transform: scale(0.97);
	}

	.pt-btn:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.pt-kbd {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 18px;
		height: 18px;
		padding-inline: 4px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 11px;
		font-weight: 600;
		line-height: 1;
	}

	.pt-btn[data-active='true'] .pt-kbd {
		background: color-mix(in oklab, var(--nv-accent-ink) 16%, transparent);
		color: var(--nv-accent-ink);
	}

	.pt-host[data-compact='true'] .pt-kbd {
		display: none;
	}

	@container (max-width: 440px) {
		.pt-bar {
			width: 100%;
			justify-content: space-between;
			padding: 3px;
			border-radius: var(--nv-r-lg);
		}

		.pt-btn {
			flex: 1 1 0;
			min-height: 44px;
			padding-inline: 6px;
			border-radius: var(--nv-r-md);
			gap: 4px;
			font-size: var(--nv-text-meta);
		}

		.pt-kbd,
		.pt-label {
			display: none;
		}
	}

	@media (pointer: coarse) {
		.pt-btn {
			min-height: 44px;
		}
	}
</style>
