<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';

	type Props = { title: string; subtitle?: string; agent?: CrewId; thinking?: boolean; phone: boolean; onclose: () => void; children: Snippet; footer?: Snippet };

	let { title, subtitle, agent, thinking = false, phone, onclose, children, footer }: Props = $props();

	let panel = $state<HTMLElement>();

	onMount(() => {
		const opener = document.activeElement;
		panel?.focus({ preventScroll: true });
		return () => {
			const isFocusLost = !document.activeElement || document.activeElement === document.body;
			if (isFocusLost && opener instanceof HTMLElement && opener.isConnected) opener.focus({ preventScroll: true });
		};
	});

	function onkeydown(event: KeyboardEvent) {
		if (event.key !== 'Escape' || event.defaultPrevented) return;
		event.stopPropagation();
		onclose();
	}
</script>

{#if phone}
	<Dialog open {title} {subtitle} {onclose} {footer}>{@render children()}</Dialog>
{:else}
	<div bind:this={panel} class="side" role="dialog" aria-label={title} tabindex="-1" {onkeydown}>
		<header>
			{#if agent}<Mascot {agent} size={32} live mood={thinking ? 'thinking' : 'idle'} />{/if}
			<div class="copy">
				<h2>{title}</h2>
				{#if subtitle}<p>{subtitle}</p>{/if}
			</div>
			<button type="button" class="close" aria-label={m.routine_close()} onclick={onclose}><Icon icon={X} size={16} /></button>
		</header>
		<div class="body" data-nv-scroll>{@render children()}</div>
		{#if footer}<footer>{@render footer()}</footer>{/if}
	</div>
{/if}

<style>
	.side {
		position: absolute;
		inset: 12px 12px 12px auto;
		z-index: 30;
		display: flex;
		width: 384px;
		max-width: calc(100% - 24px);
		flex-direction: column;
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-xl);
		outline: none;
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		animation: side-in var(--nv-dur-sheet) var(--nv-ease-drawer);
	}

	.side[role='dialog']:focus-visible {
		outline: none;
	}

	@keyframes side-in {
		from {
			opacity: 0;
			transform: translateX(24px);
		}
	}

	header {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 16px 12px 16px 20px;
	}

	.copy {
		flex: 1;
		min-width: 0;
	}

	h2 {
		margin: 0;
		font-size: 15px;
		font-weight: var(--nv-weight-medium);
		line-height: 20px;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.copy p {
		margin: 0;
		font-size: 12px;
		line-height: 18px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.close {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-self: flex-start;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.body {
		flex: 1;
		min-height: 0;
		padding: 4px 20px 20px;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	footer {
		padding: 12px 20px;
		border-top: 1px solid var(--nv-border);
	}

	@container page (min-width: 1500px) {
		.side {
			position: static;
			width: 400px;
			flex-shrink: 0;
			border-width: 0 0 0 1px;
			border-color: var(--nv-border);
			border-radius: 0;
			background: var(--nv-bg);
			box-shadow: none;
		}
	}

	@media (hover: hover) and (pointer: fine) {
		.close:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.side {
			animation: none;
		}
	}
</style>
