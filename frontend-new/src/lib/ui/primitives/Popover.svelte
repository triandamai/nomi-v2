<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		open?: boolean;
		align?: 'start' | 'end';
		side?: 'top' | 'bottom';
		ariaLabel: string;
		trigger: Snippet;
		content: Snippet;
	};

	let {
		open = $bindable(false),
		align = 'start',
		side = 'bottom',
		ariaLabel,
		trigger,
		content,
	}: Props = $props();

	let wrapEl = $state<HTMLDivElement>();
	let layerEl = $state<HTMLDivElement>();
	let panelEl = $state<HTMLDivElement>();
	let scrimEl = $state<HTMLDivElement>();

	let dragPointerId = -1;
	let dragTouchId: number | null = null;
	let dragStartX = 0;
	let dragStartY = 0;
	let dragLastY = 0;
	let dragStartTime = 0;
	let dragLastTime = 0;
	let dragOffset = 0;
	let dragActive = false;
	let dragLockY = 0;
	let dragVel = 0;
	let suppressClickUntil = 0;

	function mobilePortal(node: HTMLElement) {
		if (typeof window === 'undefined' || !window.matchMedia('(max-width: 640px)').matches) {
			return {};
		}
		const target = node.closest('[data-nv-root]') ?? document.body;
		target.appendChild(node);
		return {
			destroy() {
				if (node.parentNode === target) target.removeChild(node);
			},
		};
	}

	function close() {
		dragPointerId = -1;
		dragTouchId = null;
		dragActive = false;
		dragOffset = 0;
		open = false;
	}

	function beginSheetDrag(clientX: number, clientY: number, target: HTMLElement | null): boolean {
		if (typeof window === 'undefined' || !window.matchMedia('(max-width: 640px)').matches) return false;
		if (!panelEl) return false;
		if (target?.closest('input, textarea, select')) return false;
		if (panelEl.scrollTop > 1 && !target?.closest('.nv-pop-grab-hit')) return false;
		dragStartX = clientX;
		dragStartY = clientY;
		dragLastY = clientY;
		dragStartTime = performance.now();
		dragLastTime = dragStartTime;
		dragOffset = 0;
		dragActive = false;
		dragLockY = 0;
		dragVel = 0;
		return true;
	}

	function moveSheetDrag(clientX: number, clientY: number): 'active' | 'cancel' | 'pending' {
		if (!panelEl) return 'cancel';
		const dx = clientX - dragStartX;
		const rawDy = clientY - dragStartY;
		if (!dragActive) {
			if (Math.hypot(dx, rawDy) < 7) return 'pending';
			if (Math.abs(dx) > Math.abs(rawDy) * 1.15) return 'cancel';
			if (rawDy < 0 && panelEl.scrollHeight > panelEl.clientHeight + 2) return 'cancel';
			dragActive = true;
			dragLockY = rawDy;
			panelEl.style.transition = 'none';
			if (scrimEl) scrimEl.style.transition = 'none';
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
		if (scrimEl) {
			const h = Math.max(panelEl.offsetHeight, 1);
			const progress = Math.max(0, Math.min(1, dy / h));
			scrimEl.style.opacity = String(1 - progress);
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
		const shouldDismiss = dragOffset > h * 0.28 || (dragOffset > 22 && dragVel > 380);
		const reduced = typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const dur = reduced ? '140ms' : '240ms';

		if (shouldDismiss) {
			panelEl.style.transition = `transform ${dur} var(--nv-ease-drawer)`;
			panelEl.style.transform = 'translate3d(0, 100%, 0)';
			if (scrimEl) {
				scrimEl.style.transition = `opacity ${dur} ease-out`;
				scrimEl.style.opacity = '0';
				scrimEl.style.pointerEvents = 'none';
			}
			window.setTimeout(() => close(), reduced ? 140 : 230);
		} else {
			panelEl.style.transition = `transform ${dur} var(--nv-ease-drawer)`;
			panelEl.style.transform = 'translate3d(0, 0, 0)';
			if (scrimEl) {
				scrimEl.style.transition = `opacity ${dur} ease-out`;
				scrimEl.style.opacity = '1';
			}
		}
	}

	$effect(() => {
		if (!open || !panelEl) return;
		const el = panelEl;

		const onTouchStart = (event: TouchEvent) => {
			if (event.touches.length !== 1) return;
			const touch = event.touches[0];
			if (beginSheetDrag(touch.clientX, touch.clientY, event.target as HTMLElement | null)) {
				dragTouchId = touch.identifier;
			}
		};

		const onTouchMove = (event: TouchEvent) => {
			if (dragTouchId === null) return;
			const touch = Array.from(event.touches).find((t) => t.identifier === dragTouchId);
			if (!touch) return;
			const state = moveSheetDrag(touch.clientX, touch.clientY);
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
			if (beginSheetDrag(event.clientX, event.clientY, event.target as HTMLElement | null)) {
				dragPointerId = event.pointerId;
			}
		};

		const onWindowPointerMove = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.pointerId !== dragPointerId) return;
			const state = moveSheetDrag(event.clientX, event.clientY);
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

	$effect(() => {
		if (!open) return;
		const onDown = (event: PointerEvent) => {
			const target = event.target as Node;
			if (wrapEl?.contains(target) || layerEl?.contains(target)) return;
			close();
		};
		const onKey = (event: KeyboardEvent) => {
			if (event.key === 'Escape') close();
		};
		document.addEventListener('pointerdown', onDown, true);
		document.addEventListener('keydown', onKey);
		return () => {
			document.removeEventListener('pointerdown', onDown, true);
			document.removeEventListener('keydown', onKey);
		};
	});
</script>

<div bind:this={wrapEl} class="nv-pop-wrap">
	{@render trigger()}

	{#if open}
		<div bind:this={layerEl} class="nv-pop-layer" use:mobilePortal>
			<div
				bind:this={scrimEl}
				class="nv-pop-scrim"
				role="presentation"
				onclick={(e) => {
					e.stopPropagation();
					close();
				}}
			></div>
			<div
				bind:this={panelEl}
				class="nv-pop-panel"
				data-align={align}
				data-side={side}
				role="dialog"
				tabindex="-1"
				aria-label={ariaLabel}
			>
				<div class="nv-pop-grab-hit" aria-hidden="true">
					<span class="nv-pop-grab"></span>
				</div>
				{@render content()}
			</div>
		</div>
	{/if}
</div>

<style>
	.nv-pop-wrap {
		position: relative;
		display: inline-flex;
	}

	.nv-pop-layer {
		display: contents;
	}

	.nv-pop-panel {
		position: absolute;
		top: calc(100% + 8px);
		inset-inline-start: 0;
		z-index: 50;
		min-width: 220px;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid transparent;
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.nv-pop-panel[data-align='end'] {
		inset-inline-start: auto;
		inset-inline-end: 0;
	}

	.nv-pop-panel[data-side='top'] {
		top: auto;
		bottom: calc(100% + 8px);
		transform-origin: bottom left;
	}

	.nv-pop-scrim,
	.nv-pop-grab-hit {
		display: none;
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.nv-pop-panel {
				opacity: 0;
				transform: scale(0.97) translateY(-4px);
			}

			.nv-pop-panel[data-side='top'] {
				transform: scale(0.97) translateY(4px);
			}
		}
	}

	@media (max-width: 640px) {
		.nv-pop-scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 75;
			background: oklch(0 0 0 / 0.44);
			backdrop-filter: blur(4px);
			transition: opacity var(--nv-dur-base) var(--nv-ease-out);
		}

		.nv-pop-grab-hit {
			display: flex;
			justify-content: center;
			padding: 4px 0 10px;
			touch-action: none;
		}

		.nv-pop-grab {
			display: block;
			width: 36px;
			height: 4px;
			border-radius: 999px;
			background: var(--nv-border-strong);
		}

		.nv-pop-panel,
		.nv-pop-panel[data-side='top'],
		.nv-pop-panel[data-align='end'] {
			position: fixed;
			top: auto;
			bottom: 0;
			inset-inline: 0;
			z-index: 80;
			min-width: 0;
			max-height: 82dvh;
			overflow-y: auto;
			overscroll-behavior: contain;
			touch-action: pan-y;
			padding: 10px 14px calc(16px + env(safe-area-inset-bottom, 0px));
			border-radius: 22px 22px 0 0;
			border-bottom: 0;
			border-top: 1px solid var(--nv-border-strong);
			transition: transform 280ms var(--nv-ease-drawer);
		}

		@media (prefers-reduced-motion: no-preference) {
			@starting-style {
				.nv-pop-scrim {
					opacity: 0;
				}

				.nv-pop-panel,
				.nv-pop-panel[data-align='end'] {
					opacity: 1;
					transform: translate3d(0, 100%, 0);
				}
			}
		}
	}
</style>
