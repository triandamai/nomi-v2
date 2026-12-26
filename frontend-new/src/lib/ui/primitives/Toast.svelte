<script lang="ts">
	export type ToastEntry = {
		id: number | string;
		title: string;
		detail?: string;
		tone?: 'ok' | 'info' | 'warn' | 'danger';
	};

	type Props = {
		items: ToastEntry[];
		inline?: boolean;
	};

	let { items, inline = false }: Props = $props();
</script>

<div class="nv-toast-stack" data-inline={inline} role="status" aria-live="polite" aria-atomic="true">
	{#each items as item (item.id)}
		<div class="nv-toast-card" data-tone={item.tone ?? 'ok'}>
			<span class="nv-toast-dot" aria-hidden="true"></span>
			<div class="nv-toast-copy">
				<span class="nv-toast-title">{item.title}</span>
				{#if item.detail}
					<span class="nv-toast-detail">{item.detail}</span>
				{/if}
			</div>
		</div>
	{/each}
</div>

<style>
	.nv-toast-stack {
		position: fixed;
		right: 18px;
		bottom: var(--nv-toast-bottom, 18px);
		z-index: 90;
		display: flex;
		flex-direction: column;
		gap: 8px;
		pointer-events: none;
	}

	.nv-toast-stack[data-inline='true'] {
		position: static;
		pointer-events: auto;
	}

	.nv-toast-card {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
	}

	.nv-toast-dot {
		width: 8px;
		height: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.nv-toast-card[data-tone='info'] .nv-toast-dot {
		background: var(--nv-info);
	}

	.nv-toast-card[data-tone='warn'] .nv-toast-dot {
		background: var(--nv-warn-badge-bg);
	}

	.nv-toast-card[data-tone='danger'] .nv-toast-dot {
		background: var(--nv-danger);
	}

	.nv-toast-copy {
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.nv-toast-title {
		font-size: 13px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.nv-toast-detail {
		font-size: 12px;
		color: var(--nv-text-2);
	}

	@media (max-width: 768px) {
		.nv-toast-stack:not([data-inline='true']) {
			left: 12px;
			right: 12px;
			bottom: 72px;
		}
	}
</style>
