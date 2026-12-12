<script lang="ts">
	import type { Snippet } from 'svelte';
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		open?: boolean;
		title: string;
		size?: 'sm' | 'md' | 'lg';
		onclose?: () => void;
		children: Snippet;
		footer?: Snippet;
	};

	let {
		open = $bindable(false),
		title,
		size = 'md',
		onclose,
		children,
		footer,
	}: Props = $props();

	const titleId = $props.id();

	function close() {
		open = false;
		onclose?.();
	}

	function onkeydown(event: KeyboardEvent) {
		if (open && event.key === 'Escape') {
			event.preventDefault();
			close();
		}
	}
</script>

<svelte:window {onkeydown} />

{#if open}
	<div
		class="nv-dlg-backdrop"
		role="presentation"
		onpointerdown={(e) => e.target === e.currentTarget && close()}
	>
		<div
			class="nv-dlg-panel"
			data-size={size}
			role="dialog"
			aria-modal="true"
			aria-labelledby={titleId}
			tabindex="-1"
		>
			<span class="nv-dlg-grab" aria-hidden="true"></span>
			<div class="nv-dlg-head">
				<h2 id={titleId} class="nv-dlg-title">{title}</h2>
				<button type="button" class="nv-dlg-close" aria-label="Close dialog" onclick={close}>
					<Icon icon={X} size={15} />
				</button>
			</div>
			<div class="nv-dlg-body" data-nv-scroll>
				{@render children()}
			</div>
			{#if footer}
				<div class="nv-dlg-foot">
					{@render footer()}
				</div>
			{/if}
		</div>
	</div>
{/if}

<style>
	.nv-dlg-backdrop {
		position: fixed;
		inset: 0;
		z-index: 80;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 20px;
		background: oklch(0 0 0 / 0.56);
		backdrop-filter: blur(6px);
	}

	.nv-dlg-panel {
		display: flex;
		width: 100%;
		max-height: 85dvh;
		flex-direction: column;
		gap: 14px;
		padding: 18px 20px;
		border-radius: 16px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
	}

	.nv-dlg-panel[data-size='sm'] {
		max-width: 380px;
	}

	.nv-dlg-panel[data-size='md'] {
		max-width: 480px;
	}

	.nv-dlg-panel[data-size='lg'] {
		max-width: 600px;
	}

	.nv-dlg-grab {
		display: none;
	}

	.nv-dlg-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.nv-dlg-title {
		margin: 0;
		font-size: 15.5px;
		font-weight: 600;
		letter-spacing: -0.01em;
	}

	.nv-dlg-close {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	@media (hover: hover) {
		.nv-dlg-close:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.nv-dlg-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		overflow-y: auto;
	}

	.nv-dlg-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 4px;
	}

	@media (max-width: 640px) {
		.nv-dlg-backdrop {
			align-items: flex-end;
			padding: 0;
		}

		.nv-dlg-panel[data-size='sm'],
		.nv-dlg-panel[data-size='md'],
		.nv-dlg-panel[data-size='lg'] {
			max-width: 100%;
			border-radius: 20px 20px 0 0;
			border-bottom: 0;
			padding: 10px 16px max(20px, env(safe-area-inset-bottom, 0px));
		}

		.nv-dlg-grab {
			display: block;
			width: 36px;
			height: 4px;
			margin: 0 auto 2px;
			border-radius: 999px;
			background: var(--nv-border-strong);
		}

		.nv-dlg-close {
			width: 40px;
			height: 40px;
		}
	}
</style>
