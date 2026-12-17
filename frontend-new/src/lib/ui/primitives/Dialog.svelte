<script lang="ts">
	import type { Snippet } from 'svelte';
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		open?: boolean;
		title: string;
		subtitle?: string;
		size?: 'sm' | 'md' | 'lg';
		onclose?: () => void;
		children: Snippet;
		footer?: Snippet;
	};

	let {
		open = $bindable(false),
		title,
		subtitle,
		size = 'md',
		onclose,
		children,
		footer,
	}: Props = $props();

	const titleId = $props.id();
	let panelEl = $state<HTMLDivElement>();
	let backdropEl = $state<HTMLDivElement>();
	let dragPointerId = -1;
	let dragStartY = 0;
	let dragStartTime = 0;
	let dragLastY = 0;
	let dragLastTime = 0;
	let dragOffset = 0;
	let dragActive = false;

	function close() {
		resetDragStyles();
		open = false;
		onclose?.();
	}

	function resetDragStyles() {
		if (panelEl) {
			panelEl.style.transition = '';
			panelEl.style.transform = '';
		}
		if (backdropEl) {
			backdropEl.style.transition = '';
			backdropEl.style.opacity = '';
		}
		dragPointerId = -1;
		dragOffset = 0;
		dragActive = false;
	}

	function isSheetViewport(): boolean {
		return typeof window !== 'undefined' && window.matchMedia('(max-width: 640px)').matches;
	}

	function canStartSwipe(event: PointerEvent): boolean {
		if (!isSheetViewport() || event.button !== 0) return false;
		const target = event.target as HTMLElement | null;
		if (!target) return false;
		if (target.closest('button, a, input, textarea, select, label, [data-swipe-ignore]')) return false;
		const body = target.closest('.nv-dlg-body');
		if (body && body.scrollTop > 0) return false;
		return true;
	}

	function onSheetPointerDown(event: PointerEvent) {
		if (!panelEl || !canStartSwipe(event)) return;
		dragPointerId = event.pointerId;
		dragStartY = event.clientY;
		dragLastY = event.clientY;
		dragStartTime = performance.now();
		dragLastTime = dragStartTime;
		dragOffset = 0;
		dragActive = false;
	}

	function onSheetPointerMove(event: PointerEvent) {
		if (event.pointerId !== dragPointerId || !panelEl) return;
		const rawDy = event.clientY - dragStartY;
		if (!dragActive) {
			if (Math.abs(rawDy) < 6) return;
			dragActive = true;
			panelEl.setPointerCapture?.(event.pointerId);
			panelEl.style.transition = 'none';
			if (backdropEl) backdropEl.style.transition = 'none';
		}
		const dy = rawDy < 0 ? rawDy * 0.2 : rawDy;
		dragOffset = dy;
		dragLastY = event.clientY;
		dragLastTime = performance.now();
		panelEl.style.transform = `translateY(${dy}px)`;
		if (backdropEl) {
			const h = Math.max(panelEl.offsetHeight, 1);
			const progress = Math.max(0, Math.min(1, dy / h));
			backdropEl.style.opacity = String(1 - progress);
		}
	}

	function onSheetPointerUp(event: PointerEvent) {
		if (event.pointerId !== dragPointerId || !panelEl) return;
		const wasActive = dragActive;
		dragPointerId = -1;
		dragActive = false;
		if (!wasActive) return;
		const elapsed = Math.max(1, performance.now() - dragLastTime);
		const totalElapsed = Math.max(1, performance.now() - dragStartTime);
		const instantVelocity = ((event.clientY - dragLastY) / elapsed) * 1000;
		const avgVelocity = ((event.clientY - dragStartY) / totalElapsed) * 1000;
		const velocity = Math.max(instantVelocity, avgVelocity);
		const h = Math.max(panelEl.offsetHeight, 1);
		const shouldDismiss = dragOffset > h * 0.35 || (dragOffset > 28 && velocity > 500);

		const reduced = typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const dur = reduced ? '140ms' : '260ms';
		const curve = 'var(--nv-ease-drawer)';

		if (shouldDismiss) {
			panelEl.style.transition = `transform ${dur} ${curve}`;
			panelEl.style.transform = 'translateY(100%)';
			if (backdropEl) {
				backdropEl.style.transition = `opacity ${dur} ease-out`;
				backdropEl.style.opacity = '0';
				backdropEl.style.pointerEvents = 'none';
			}
			window.setTimeout(() => close(), reduced ? 140 : 250);
		} else {
			panelEl.style.transition = `transform ${dur} ${curve}`;
			panelEl.style.transform = 'translateY(0)';
			if (backdropEl) {
				backdropEl.style.transition = `opacity ${dur} ease-out`;
				backdropEl.style.opacity = '1';
			}
		}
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
		bind:this={backdropEl}
		class="nv-dlg-backdrop"
		role="presentation"
		onpointerdown={(e) => e.target === e.currentTarget && close()}
	>
		<div
			bind:this={panelEl}
			class="nv-dlg-panel"
			data-size={size}
			role="dialog"
			aria-modal="true"
			aria-labelledby={titleId}
			tabindex="-1"
			onpointerdown={onSheetPointerDown}
			onpointermove={onSheetPointerMove}
			onpointerup={onSheetPointerUp}
			onpointercancel={onSheetPointerUp}
		>
			<div class="nv-dlg-grab-wrap" aria-hidden="true">
				<span class="nv-dlg-grab"></span>
			</div>
			<div class="nv-dlg-head">
				<div class="nv-dlg-head-copy">
					<h2 id={titleId} class="nv-dlg-title">{title}</h2>
					{#if subtitle}
						<p class="nv-dlg-subtitle">{subtitle}</p>
					{/if}
				</div>
				<button type="button" class="nv-dlg-close" aria-label="Close dialog" onclick={close}>
					<Icon icon={X} size={16} />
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
		background: oklch(0 0 0 / 0.48);
		backdrop-filter: blur(6px);
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.nv-dlg-panel {
		container-type: inline-size;
		display: flex;
		width: 100%;
		max-height: 85dvh;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-xl);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
		transition: opacity var(--nv-dur-menu) var(--nv-ease-out), transform var(--nv-dur-menu) var(--nv-ease-out);
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.nv-dlg-backdrop {
				opacity: 0;
			}

			.nv-dlg-panel {
				opacity: 0;
				transform: scale(0.97) translateY(6px);
			}
		}
	}

	@media (max-width: 640px) and (prefers-reduced-motion: no-preference) {
		@starting-style {
			.nv-dlg-panel {
				opacity: 0;
				transform: translateY(32px);
			}
		}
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

	.nv-dlg-grab-wrap {
		display: none;
	}

	.nv-dlg-grab {
		display: block;
		width: 36px;
		height: 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.nv-dlg-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 15px 20px;
		border-bottom: 1px solid var(--nv-border);
	}

	.nv-dlg-head-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.nv-dlg-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.nv-dlg-subtitle {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.nv-dlg-close {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		margin-inline-end: -4px;
		border-radius: var(--nv-r-sm);
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.nv-dlg-close:active {
		transform: scale(0.94);
	}

	@media (hover: hover) and (pointer: fine) {
		.nv-dlg-close:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.nv-dlg-body {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 18px 20px;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.nv-dlg-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 12px 20px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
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
		}

		.nv-dlg-grab-wrap {
			display: flex;
			justify-content: center;
			padding: 10px 0 2px;
			touch-action: none;
		}

		.nv-dlg-head {
			padding: 10px 16px 14px;
			touch-action: pan-x;
		}

		.nv-dlg-body {
			padding: 16px;
		}

		.nv-dlg-foot {
			padding: 12px 16px max(16px, env(safe-area-inset-bottom, 0px));
		}

		.nv-dlg-foot :global(.nv-btn) {
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.nv-dlg-close {
			width: 38px;
			height: 38px;
		}
	}
</style>
