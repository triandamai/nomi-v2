<script lang="ts">
	import { Brush, MessageSquare, MousePointer2, PenLine, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { CANVAS_MODES, SHORTCUTS, toolFor, type CanvasMode, type CanvasTool, type Pointing } from '$lib/canvas/modes';
	import { m } from '$lib/paraglide/messages';

	type Props = {
		mode: CanvasMode;
		pointing?: Pointing;
		comments?: number;
		tools?: readonly CanvasTool[];
		enabled?: boolean;
		phone?: boolean;
		onmode: (mode: CanvasMode) => void;
		onclose?: () => void;
	};

	let { mode, pointing = 'ready', comments = 0, tools = CANVAS_MODES, enabled = true, phone = false, onmode, onclose }: Props = $props();

	const looks = {
		edit: { icon: PenLine, label: m.canvas_edit },
		select: { icon: MousePointer2, label: m.canvas_select },
		draw: { icon: Brush, label: m.canvas_draw },
		comment: { icon: MessageSquare, label: m.canvas_comment },
	};
	const shown = $derived(tools.filter((tool) => pointing !== 'none' || tool === 'draw' || tool === 'comment'));
	const closable = $derived(phone || mode !== 'browse');

	function handleKey(event: KeyboardEvent) {
		if (!enabled || event.defaultPrevented) return;
		const next = toolFor(event);
		if (!next || next === mode || (next !== 'browse' && !shown.includes(next))) return;
		event.preventDefault();
		onmode(next);
	}

	function close() {
		onmode('browse');
		onclose?.();
	}
</script>

<svelte:window onkeydown={handleKey} />

<div class="ct" data-phone={phone ? '' : undefined}>
	<div class="ct-bar" role="toolbar" aria-label={m.canvas_tools()}>
		{#each shown as tool (tool)}
			{@const { icon, label } = looks[tool]}
			<button type="button" class="ct-tool" aria-pressed={mode === tool} title={phone ? undefined : `${label()} (${SHORTCUTS[tool]})`} onclick={() => onmode(mode === tool ? 'browse' : tool)}>
				<Icon {icon} size={phone ? 18 : 15} />
				<span>{label()}</span>
				{#if tool === 'comment' && comments > 0}<span class="ct-count">{comments}</span>{/if}
			</button>
		{/each}
		{#if closable}
			<button type="button" class="ct-tool ct-close" aria-label={m.canvas_done()} title={phone ? undefined : `${m.canvas_done()} (Esc)`} onclick={close}>
				<Icon icon={X} size={phone ? 18 : 15} />
			</button>
		{/if}
	</div>
</div>

<style>
	.ct {
		container-type: inline-size;
		display: flex;
		width: 100%;
		justify-content: center;
		pointer-events: none;
	}

	.ct-bar {
		display: flex;
		max-width: 100%;
		gap: 2px;
		padding: 4px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
	}

	.ct-tool {
		position: relative;
		display: inline-flex;
		min-width: 32px;
		height: 32px;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 0 10px;
		border: 0;
		border-radius: var(--nv-r-md);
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
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ct-close {
		padding: 0;
	}

	.ct-tool[aria-pressed='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ct-tool:active {
		transform: scale(0.97);
	}

	.ct-tool:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	@media (hover: hover) {
		.ct-tool:hover:not([aria-pressed='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ct-count {
		min-width: 18px;
		padding: 0 5px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		line-height: 18px;
		text-align: center;
	}

	.ct[data-phone] .ct-bar {
		width: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		box-shadow: none;
	}

	.ct[data-phone] .ct-tool {
		height: 48px;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		padding: 0 4px;
		font-size: var(--nv-text-meta);
		line-height: 16px;
	}

	.ct[data-phone] .ct-close {
		flex: 0 0 44px;
	}

	.ct[data-phone] .ct-count {
		position: absolute;
		top: 2px;
		left: calc(50% + 6px);
	}

	@container (max-width: 460px) {
		.ct:not([data-phone]) .ct-tool span:not(.ct-count) {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
	}

	@media (pointer: coarse) {
		.ct:not([data-phone]) .ct-tool {
			min-width: 44px;
			height: 44px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.ct-tool {
			transition: none;
		}

		.ct-tool:active {
			transform: none;
		}
	}
</style>
