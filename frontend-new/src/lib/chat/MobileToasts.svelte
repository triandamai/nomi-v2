<script lang="ts">
	import '$lib/ui/tokens.css';
	import { Check, CircleAlert, Info } from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { raise, topLayer } from '$lib/ds/overlays/topLayer';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';

	type Props = {
		theme?: 'light' | 'dark' | 'system';
	};

	let { theme = 'system' }: Props = $props();

	const resolvedTheme = $derived<'light' | 'dark'>(
		theme === 'light' || theme === 'dark'
			? theme
			: browser && window.matchMedia('(prefers-color-scheme: light)').matches
				? 'light'
				: 'dark',
	);

	const ERROR_MS = 10_000;

	$effect(() => {
		const errors = toasts.items.filter((toast) => toast.kind === 'error');
		const timers = errors.map((toast) => setTimeout(() => toasts.dismiss(toast.id), ERROR_MS));
		return () => timers.forEach(clearTimeout);
	});

	let region = $state<HTMLElement>();
	$effect(() => {
		if (toasts.items.length && region) raise(region);
	});
</script>

<div class="contents">
	<section
		bind:this={region}
		{@attach topLayer}
		popover="manual"
		data-nv-root
		data-theme={resolvedTheme}
		aria-label={m.toast_region()}
		class="mt-region"
	>
		{#each toasts.items as toast (toast.id)}
			{@const glyph = toast.icon ?? (toast.kind === 'success' ? Check : toast.kind === 'error' ? CircleAlert : Info)}
			<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
			<div
				class="mt-card"
				data-kind={toast.kind}
				role={toast.kind === 'error' ? 'alert' : 'status'}
				onclick={(event) => !(event.target as HTMLElement).closest('button') && toasts.dismiss(toast.id)}
			>
				<span class="mt-ic" aria-hidden="true">
					<Icon icon={glyph} size={16} />
				</span>
				<span class="mt-copy">
					<span class="mt-title">{toast.title}</span>
					{#if toast.detail}
						<span class="mt-detail">{toast.detail}</span>
					{/if}
				</span>
				{#if toast.action}
					{@const act = toast.action}
					<button
						type="button"
						class="mt-act"
						onclick={() => {
							act.onclick();
							toasts.dismiss(toast.id);
						}}
					>
						{act.label}
					</button>
				{/if}
			</div>
		{/each}
	</section>
</div>

<style>
	.mt-region[data-nv-root] {
		pointer-events: none;
		position: fixed;
		inset-inline: 14px;
		top: calc(10px + env(safe-area-inset-top, 0px));
		bottom: auto;
		margin: 0;
		width: auto;
		display: flex;
		flex-direction: column;
		gap: 8px;
		overflow: visible;
		border: 0;
		background: transparent;
		padding: 0;
	}

	.mt-card {
		pointer-events: auto;
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 46px;
		padding: 10px 14px;
		border-radius: 16px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
		animation: mt-enter 200ms var(--nv-ease-out);
	}

	.mt-card[data-kind='error'] {
		border-color: color-mix(in oklab, var(--nv-danger) 42%, var(--nv-border-strong));
	}

	.mt-card[data-kind='success'] .mt-ic {
		color: var(--nv-accent-text);
	}

	.mt-card[data-kind='error'] .mt-ic {
		color: var(--nv-danger);
	}

	.mt-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.mt-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.mt-title {
		font-size: 13.5px;
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.mt-detail {
		font-size: 12px;
		line-height: 1.35;
		color: var(--nv-text-2);
	}

	.mt-act {
		flex-shrink: 0;
		min-height: 32px;
		padding: 0 10px;
		border: 0;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
	}

	.mt-act:active {
		transform: scale(0.95);
	}

	@keyframes mt-enter {
		from {
			opacity: 0;
			transform: translateY(-8px) scale(0.98);
		}
		to {
			opacity: 1;
			transform: translateY(0) scale(1);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.mt-card {
			animation: none;
		}
	}
</style>
