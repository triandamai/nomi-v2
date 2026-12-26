<script lang="ts">
	import '$lib/ui/scrim.css';
	import type { Snippet } from 'svelte';
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		open?: boolean;
		title: string;
		subtitle?: string;
		size?: 'sm' | 'md' | 'lg';
		plain?: boolean;
		acts?: Snippet;
		onclose?: () => void;
		children: Snippet;
		footer?: Snippet;
	};

	let {
		open = $bindable(false),
		title,
		subtitle,
		size = 'md',
		plain = false,
		acts,
		onclose,
		children,
		footer,
	}: Props = $props();

	const titleId = $props.id();
	let panelEl = $state<HTMLDivElement>();
	let backdropEl = $state<HTMLDivElement>();
	let dragPointerId = -1;
	let dragTouchId: number | null = null;
	let dragStartX = 0;
	let dragStartY = 0;
	let dragLastY = 0;
	let dragLastTime = 0;
	let dragOffset = 0;
	let dragActive = false;
	let dragLockY = 0;
	let dragVel = 0;
	let suppressClickUntil = 0;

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
			backdropEl.style.pointerEvents = '';
		}
		dragPointerId = -1;
		dragTouchId = null;
		dragOffset = 0;
		dragActive = false;
	}

	function isSheetViewport(): boolean {
		return typeof window !== 'undefined' && window.matchMedia('(max-width: 640px)').matches;
	}

	function beginSheetDrag(clientX: number, clientY: number, target: HTMLElement | null): boolean {
		if (!isSheetViewport() || !panelEl || !target) return false;
		if (target.closest('input, textarea, select, [data-swipe-ignore]')) return false;
		const onHandle = Boolean(target.closest('.nv-dlg-grab-wrap, .nv-dlg-head'));
		if (!onHandle) {
			const body = target.closest('.nv-dlg-body');
			if (body && body.scrollTop > 1) return false;
		}
		dragStartX = clientX;
		dragStartY = clientY;
		dragLastY = clientY;
		dragLastTime = performance.now();
		dragOffset = 0;
		dragActive = false;
		dragLockY = 0;
		dragVel = 0;
		return true;
	}

	function moveSheetDrag(clientX: number, clientY: number, target: HTMLElement | null): 'active' | 'cancel' | 'pending' {
		if (!panelEl) return 'cancel';
		const dx = clientX - dragStartX;
		const rawDy = clientY - dragStartY;
		if (!dragActive) {
			if (Math.hypot(dx, rawDy) < 7) return 'pending';
			if (Math.abs(dx) > Math.abs(rawDy) * 1.15) return 'cancel';
			const onHandle = Boolean(target?.closest('.nv-dlg-grab-wrap, .nv-dlg-head'));
			const body = panelEl.querySelector('.nv-dlg-body');
			if (rawDy < 0 && !onHandle && body && body.scrollHeight > body.clientHeight + 2) return 'cancel';
			dragActive = true;
			dragLockY = rawDy;
			panelEl.style.transition = 'none';
			if (backdropEl) backdropEl.style.transition = 'none';
		}
		const now = performance.now();
		const dt = Math.max(4, now - dragLastTime);
		const instant = ((clientY - dragLastY) / dt) * 1000;
		dragVel = dragVel * 0.45 + instant * 0.55;
		dragLastY = clientY;
		dragLastTime = now;

		const delta = rawDy - dragLockY;
		const dy = delta < 0 ? delta * 0.18 : delta;
		dragOffset = dy;
		panelEl.style.transform = `translate3d(0, ${dy.toFixed(2)}px, 0)`;
		if (backdropEl) {
			const h = Math.max(panelEl.offsetHeight, 1);
			const progress = Math.max(0, Math.min(1, dy / h));
			backdropEl.style.opacity = String(1 - progress);
		}
		return 'active';
	}

	function finishSheetDrag() {
		const wasActive = dragActive;
		dragPointerId = -1;
		dragTouchId = null;
		dragActive = false;
		if (!wasActive || !panelEl) return;

		suppressClickUntil = performance.now() + 250;
		const h = Math.max(panelEl.offsetHeight, 1);
		const shouldDismiss = dragOffset > h * 0.28 || (dragOffset > 24 && dragVel > 380);
		const reduced = typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const dur = reduced ? '140ms' : '240ms';

		if (shouldDismiss) {
			panelEl.style.transition = `transform ${dur} var(--nv-ease-drawer)`;
			panelEl.style.transform = 'translate3d(0, 100%, 0)';
			if (backdropEl) {
				backdropEl.style.transition = `opacity ${dur} ease-out`;
				backdropEl.style.opacity = '0';
				backdropEl.style.pointerEvents = 'none';
			}
			window.setTimeout(() => close(), reduced ? 140 : 230);
		} else {
			panelEl.style.transition = `transform ${dur} var(--nv-ease-drawer)`;
			panelEl.style.transform = 'translate3d(0, 0, 0)';
			if (backdropEl) {
				backdropEl.style.transition = `opacity ${dur} ease-out`;
				backdropEl.style.opacity = '1';
			}
		}
	}

	$effect(() => {
		if (!open || !panelEl) return;
		const el = panelEl;
		let startTarget: HTMLElement | null = null;

		const onTouchStart = (event: TouchEvent) => {
			if (event.touches.length !== 1) return;
			const touch = event.touches[0];
			const target = event.target as HTMLElement | null;
			if (beginSheetDrag(touch.clientX, touch.clientY, target)) {
				dragTouchId = touch.identifier;
				startTarget = target;
			}
		};

		const onTouchMove = (event: TouchEvent) => {
			if (dragTouchId === null) return;
			const touch = Array.from(event.touches).find((t) => t.identifier === dragTouchId);
			if (!touch) return;
			const state = moveSheetDrag(touch.clientX, touch.clientY, startTarget);
			if (state === 'cancel') {
				dragTouchId = null;
				return;
			}
			if (state === 'active' && event.cancelable) {
				event.preventDefault();
			}
		};

		const onTouchEnd = (event: TouchEvent) => {
			if (dragTouchId === null) return;
			if (Array.from(event.changedTouches).some((t) => t.identifier === dragTouchId)) {
				finishSheetDrag();
			}
		};

		const onPointerDown = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.button !== 0) return;
			const target = event.target as HTMLElement | null;
			if (beginSheetDrag(event.clientX, event.clientY, target)) {
				dragPointerId = event.pointerId;
				startTarget = target;
			}
		};

		const onWindowPointerMove = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.pointerId !== dragPointerId) return;
			const state = moveSheetDrag(event.clientX, event.clientY, startTarget);
			if (state === 'cancel') dragPointerId = -1;
		};

		const onWindowPointerUp = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.pointerId !== dragPointerId) return;
			finishSheetDrag();
		};

		const onClickCapture = (event: MouseEvent) => {
			if (performance.now() < suppressClickUntil) {
				event.preventDefault();
				event.stopPropagation();
			}
		};

		el.addEventListener('touchstart', onTouchStart, { passive: true, capture: true });
		el.addEventListener('touchmove', onTouchMove, { passive: false, capture: true });
		el.addEventListener('touchend', onTouchEnd, { passive: true, capture: true });
		el.addEventListener('touchcancel', onTouchEnd, { passive: true, capture: true });
		el.addEventListener('pointerdown', onPointerDown, { capture: true });
		el.addEventListener('click', onClickCapture, { capture: true });
		window.addEventListener('pointermove', onWindowPointerMove);
		window.addEventListener('pointerup', onWindowPointerUp);
		window.addEventListener('pointercancel', onWindowPointerUp);

		return () => {
			el.removeEventListener('touchstart', onTouchStart, true);
			el.removeEventListener('touchmove', onTouchMove, true);
			el.removeEventListener('touchend', onTouchEnd, true);
			el.removeEventListener('touchcancel', onTouchEnd, true);
			el.removeEventListener('pointerdown', onPointerDown, true);
			el.removeEventListener('click', onClickCapture, true);
			window.removeEventListener('pointermove', onWindowPointerMove);
			window.removeEventListener('pointerup', onWindowPointerUp);
			window.removeEventListener('pointercancel', onWindowPointerUp);
		};
	});

	function portal(node: HTMLElement) {
		const target = node.closest('[data-nv-root]') ?? document.body;
		if (node.parentElement !== target) {
			target.appendChild(node);
		}
		return () => {
			node.remove();
		};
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
		{@attach portal}
		class="nv-dlg-backdrop"
		role="presentation"
		onclick={(e) => {
			if (e.target === e.currentTarget) {
				e.stopPropagation();
				close();
			}
		}}
	>
		<div
			bind:this={panelEl}
			class="nv-dlg-panel"
			data-size={size}
			role="dialog"
			aria-modal="true"
			aria-labelledby={titleId}
			tabindex="-1"
		>
			<div class="nv-dlg-grab-wrap" aria-hidden="true">
				<span class="nv-dlg-grab"></span>
			</div>
			<div class="nv-dlg-head" data-plain={plain ? '' : undefined}>
				<div class="nv-dlg-head-copy">
					<h2 id={titleId} class="nv-dlg-title">{title}</h2>
					{#if subtitle}
						<p class="nv-dlg-subtitle">{subtitle}</p>
					{/if}
				</div>
				{#if acts}<div class="nv-dlg-acts">{@render acts()}</div>{/if}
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
		background: var(--nv-scrim);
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
				opacity: 1;
				transform: translate3d(0, 100%, 0);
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

	.nv-dlg-head[data-plain] {
		padding-bottom: 4px;
		border-bottom: 0;
	}

	.nv-dlg-acts {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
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
		font-weight: var(--nv-weight-medium, 500);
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
			border-radius: 22px 22px 0 0;
			border-inline: 0;
			border-bottom: 0;
			touch-action: pan-y;
			transition: transform 280ms var(--nv-ease-drawer);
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

		.nv-dlg-head[data-plain] {
			padding-bottom: 0;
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
