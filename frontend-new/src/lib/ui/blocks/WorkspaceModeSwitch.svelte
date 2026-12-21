<script lang="ts">
	import { Layers, MessageSquare } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type WorkspaceMode = 'crew' | 'app';

	export type WorkspaceModeSwitchProps = {
		active: WorkspaceMode;
		crewLabel?: string;
		appLabel?: string;
		ariaLabel?: string;
		onSelect?: (mode: WorkspaceMode) => void;
		class?: string;
	};

	let {
		active,
		crewLabel = 'Crew',
		appLabel = 'App',
		ariaLabel = 'Workspace mode',
		onSelect,
		class: className = '',
	}: WorkspaceModeSwitchProps = $props();

	let tabEls = $state<(HTMLButtonElement | null)[]>([null, null]);

	function pick(mode: WorkspaceMode) {
		onSelect?.(mode);
	}

	function handleKeydown(event: KeyboardEvent) {
		if (
			event.key !== 'ArrowLeft' &&
			event.key !== 'ArrowRight' &&
			event.key !== 'Home' &&
			event.key !== 'End'
		) {
			return;
		}
		event.preventDefault();
		const next: WorkspaceMode =
			event.key === 'Home'
				? 'crew'
				: event.key === 'End'
					? 'app'
					: active === 'crew'
						? 'app'
						: 'crew';
		pick(next);
		tabEls[next === 'crew' ? 0 : 1]?.focus();
	}
</script>

<div
	class={`wms-switch ${className}`.trim()}
	role="tablist"
	tabindex="-1"
	aria-label={ariaLabel}
	data-workspace-mode-switch=""
	onkeydown={handleKeydown}
>
	<button
		bind:this={tabEls[0]}
		type="button"
		role="tab"
		aria-selected={active === 'crew'}
		tabindex={active === 'crew' ? 0 : -1}
		class="wms-tab"
		data-active={active === 'crew' ? 'true' : undefined}
		onclick={() => pick('crew')}
	>
		<Icon icon={MessageSquare} size={14} />
		<span>{crewLabel}</span>
	</button>
	<button
		bind:this={tabEls[1]}
		type="button"
		role="tab"
		aria-selected={active === 'app'}
		tabindex={active === 'app' ? 0 : -1}
		class="wms-tab"
		data-active={active === 'app' ? 'true' : undefined}
		onclick={() => pick('app')}
	>
		<Icon icon={Layers} size={14} />
		<span>{appLabel}</span>
	</button>
</div>

<style>
	.wms-switch {
		box-sizing: border-box;
		display: grid;
		width: 100%;
		height: 38px;
		align-items: center;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 4px;
		padding: 4px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.wms-tab {
		box-sizing: border-box;
		display: inline-flex;
		min-width: 0;
		height: 28px;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding-inline: 8px;
		border: 1px solid transparent;
		border-radius: calc(var(--nv-r-md) - 4px);
		background: transparent;
		color: var(--nv-text-3);
		font: 500 var(--nv-text-control) / 1 inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.wms-tab :global(svg) {
		flex-shrink: 0;
	}

	.wms-tab:active {
		transform: scale(0.97);
	}

	.wms-tab[aria-selected='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		box-shadow: var(--nv-specular);
	}

	@media (hover: hover) and (pointer: fine) {
		.wms-tab:hover:not([aria-selected='true']) {
			color: var(--nv-text);
		}
	}
</style>
