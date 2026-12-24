<script lang="ts">
	import '$lib/ui/scrim.css';
	import { browser } from '$app/environment';
	import { ArrowUpRight, ChevronRight, ChevronUp, Pin, X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { SidebarThread } from '$lib/adapters/shell';
	import {
		applySheetRubberBand,
		BUTTON_SPRING,
		DRAG_SPRING,
		shouldExpandSheet,
		stepSpring,
	} from './drawerSpring';

	type Props = {
		threads: SidebarThread[];
	};

	let { threads }: Props = $props();

	const PEEK_CONTENT_H = 168;

	let expanded = $state(false);
	let sheetEl = $state<HTMLElement>();
	let dragHeadEl = $state<HTMLDivElement>();
	let scrimEl = $state<HTMLDivElement>();
	let peekRailEl = $state<HTMLDivElement>();
	let expandedWrapEl = $state<HTMLDivElement>();
	let listEl = $state<HTMLDivElement>();
	let chevronEl = $state<HTMLSpanElement>();

	let sheetY = 0;
	let sheetVel = 0;
	let sheetMaxY = 420;
	let sheetRaf = 0;
	let sheetTarget = 420;
	let sheetCfg = BUTTON_SPRING;
	let sheetLastFrame = 0;
	let lastSyncedExpanded = false;
	let initialized = false;

	let gPointerId = -1;
	let gTouchId: number | null = null;
	let gStartX = 0;
	let gStartY = 0;
	let gLastY = 0;
	let gLastTime = 0;
	let gStartPos = 0;
	let gLockOffsetY = 0;
	let gWasExpanded = false;
	let gAxis: 'y' | 'ignore' | null = null;
	let gDragging = false;
	let gVel = 0;
	let gTarget: HTMLElement | null = null;
	let suppressClickUntil = 0;

	const peekThreads = $derived(threads.slice(0, 8));

	function cardTitle(thread: SidebarThread): string {
		const isMulti = Boolean(thread.members && thread.members.length > 1);
		if (thread.group === 'crew' && !isMulti && thread.roleTag.trim()) {
			return thread.roleTag.trim();
		}
		return thread.title.trim() || thread.roleTag.trim() || 'Chat';
	}

	function cardSubtitle(thread: SidebarThread): string {
		const title = cardTitle(thread);
		const cleanPreview = thread.preview.trim();
		if (cleanPreview && cleanPreview.toLowerCase() !== title.toLowerCase()) {
			return cleanPreview;
		}
		const cleanTitle = thread.title.trim();
		if (cleanTitle && cleanTitle.toLowerCase() !== title.toLowerCase()) {
			return cleanTitle;
		}
		if (thread.members && thread.members.length > 1) {
			return `Group · ${thread.members.length} crew`;
		}
		return thread.group === 'workspace' ? 'App building room' : 'Direct chat';
	}

	function measureMaxY(): number {
		if (!sheetEl) return 420;
		const fullH = sheetEl.offsetHeight;
		const peekH = (dragHeadEl?.offsetHeight || 64) + (peekRailEl?.offsetHeight || 104);
		if (fullH <= peekH) return 0;
		return Math.max(0, fullH - peekH);
	}

	function stopSpring() {
		if (sheetRaf) {
			cancelAnimationFrame(sheetRaf);
			sheetRaf = 0;
		}
		sheetLastFrame = 0;
	}

	function paint(y: number, isActive: boolean, allowScrimClick: boolean) {
		if (!sheetEl || !scrimEl) return;
		const maxY = Math.max(1, sheetMaxY);
		const progress = Math.max(0, Math.min(1, 1 - y / maxY));

		sheetEl.style.willChange = isActive ? 'transform' : '';
		sheetEl.style.transform = `translate3d(0, ${y.toFixed(2)}px, 0)`;
		sheetEl.style.zIndex = progress > 0.01 ? '70' : '30';

		scrimEl.style.opacity = progress.toFixed(3);
		scrimEl.style.visibility = progress > 0.005 ? 'visible' : 'hidden';
		scrimEl.style.pointerEvents = allowScrimClick ? 'auto' : 'none';

		if (chevronEl) {
			chevronEl.style.transform = `rotate(${(progress * 180).toFixed(1)}deg)`;
		}
		if (peekRailEl) {
			const peekOp = Math.max(0, Math.min(1, 1 - progress * 2.4));
			peekRailEl.style.opacity = peekOp.toFixed(3);
			peekRailEl.style.pointerEvents = progress < 0.3 && !gDragging ? 'auto' : 'none';
		}
		if (expandedWrapEl) {
			const expOp = Math.max(0, Math.min(1, (progress - 0.14) * 1.65));
			expandedWrapEl.style.opacity = expOp.toFixed(3);
			expandedWrapEl.style.pointerEvents = progress > 0.45 && !gDragging ? 'auto' : 'none';
		}
	}

	function animateTo(targetY: number, initialVel: number, fromDrag: boolean) {
		stopSpring();
		if (!browser) return;
		const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const opening = targetY <= 1;
		if (reduced) {
			sheetY = targetY;
			sheetVel = 0;
			paint(sheetY, false, opening);
			return;
		}
		sheetTarget = targetY;
		sheetVel = initialVel;
		sheetCfg = fromDrag ? DRAG_SPRING : BUTTON_SPRING;
		sheetLastFrame = performance.now();

		const tick = (now: number) => {
			const dt = (now - sheetLastFrame) / 1000;
			sheetLastFrame = now;
			const next = stepSpring({ x: sheetY, v: sheetVel }, sheetTarget, dt, sheetCfg);
			sheetY = next.x;
			sheetVel = next.v;
			if (next.done) {
				sheetRaf = 0;
				sheetY = sheetTarget;
				sheetVel = 0;
				paint(sheetY, false, sheetTarget <= 1);
				return;
			}
			paint(sheetY, true, sheetTarget <= 1);
			sheetRaf = requestAnimationFrame(tick);
		};

		paint(sheetY, true, opening);
		sheetRaf = requestAnimationFrame(tick);
	}

	function setExpanded(next: boolean) {
		if (expanded === next) return;
		expanded = next;
	}

	function toggleExpanded() {
		if (performance.now() < suppressClickUntil) return;
		setExpanded(!expanded);
	}

	$effect(() => {
		if (!browser || threads.length === 0 || !sheetEl) return;
		const syncLayout = () => {
			const nextMax = measureMaxY();
			if (nextMax <= 0) return;
			sheetMaxY = nextMax;
			if (!initialized) {
				initialized = true;
				sheetY = expanded ? 0 : sheetMaxY;
				lastSyncedExpanded = expanded;
				paint(sheetY, false, expanded);
			} else if (!gDragging && !sheetRaf) {
				sheetY = expanded ? 0 : sheetMaxY;
				paint(sheetY, false, expanded);
			}
		};
		syncLayout();
		const ro = new ResizeObserver(syncLayout);
		ro.observe(sheetEl);
		window.addEventListener('resize', syncLayout);
		return () => {
			ro.disconnect();
			window.removeEventListener('resize', syncLayout);
			stopSpring();
		};
	});

	$effect(() => {
		const isExp = expanded;
		if (!browser || !initialized) return;
		if (isExp === lastSyncedExpanded) return;
		lastSyncedExpanded = isExp;
		sheetMaxY = measureMaxY();
		animateTo(isExp ? 0 : sheetMaxY, sheetVel, false);
	});

	function beginVerticalGesture(clientX: number, clientY: number, target: HTMLElement | null): boolean {
		if (!browser || !sheetEl) return false;
		if (target?.closest('.rd-close-btn, .rd-all-link, .rd-foot-link')) return false;

		sheetMaxY = measureMaxY();
		gStartX = clientX;
		gStartY = clientY;
		gLastY = clientY;
		gLastTime = performance.now();
		gStartPos = sheetY;
		gWasExpanded = expanded;
		gLockOffsetY = 0;
		gAxis = null;
		gDragging = false;
		gVel = 0;
		gTarget = target;
		return true;
	}

	function moveVerticalGesture(clientX: number, clientY: number): 'active' | 'ignore' | 'pending' {
		if (!sheetEl) return 'ignore';
		const dx = clientX - gStartX;
		const dy = clientY - gStartY;

		if (!gAxis) {
			if (Math.hypot(dx, dy) < 8) return 'pending';
			if (Math.abs(dx) > Math.abs(dy) * 1.1) {
				gAxis = 'ignore';
				return 'ignore';
			}
			const inHeader = Boolean(gTarget?.closest('.rd-drag-head'));
			const inList = Boolean(gTarget?.closest('.rd-list'));

			if (gWasExpanded && inList && !inHeader) {
				const scrolledTop = (listEl?.scrollTop ?? 0) <= 1;
				if (!scrolledTop || dy <= 0) {
					gAxis = 'ignore';
					return 'ignore';
				}
			}
			if (!gWasExpanded && !inHeader && dy > 0) {
				gAxis = 'ignore';
				return 'ignore';
			}

			gAxis = 'y';
			gDragging = true;
			stopSpring();
			gStartPos = sheetY;
			gLockOffsetY = dy;
			document.body.style.userSelect = 'none';
		}

		if (gAxis !== 'y') return 'ignore';

		const now = performance.now();
		const dt = Math.max(4, now - gLastTime);
		const instantVel = ((clientY - gLastY) / dt) * 1000;
		gVel = gVel * 0.45 + instantVel * 0.55;
		gLastY = clientY;
		gLastTime = now;

		const rawY = gStartPos + (dy - gLockOffsetY);
		sheetY = applySheetRubberBand(rawY, 0, sheetMaxY, 0.16);
		sheetVel = gVel;
		paint(sheetY, true, false);
		return 'active';
	}

	function endVerticalGesture() {
		const wasDragging = gDragging;
		gPointerId = -1;
		gTouchId = null;
		gAxis = null;
		gDragging = false;
		gTarget = null;
		document.body.style.userSelect = '';
		if (!wasDragging) return;

		suppressClickUntil = performance.now() + 260;
		const nextExpanded = shouldExpandSheet(sheetY, sheetMaxY, gVel, gWasExpanded);
		lastSyncedExpanded = nextExpanded;
		expanded = nextExpanded;
		animateTo(nextExpanded ? 0 : sheetMaxY, gVel, true);
	}

	$effect(() => {
		if (!browser || threads.length === 0 || !sheetEl) return;
		const el = sheetEl;

		const onTouchStart = (event: TouchEvent) => {
			if (event.touches.length !== 1) return;
			const touch = event.touches[0];
			if (beginVerticalGesture(touch.clientX, touch.clientY, event.target as HTMLElement | null)) {
				gTouchId = touch.identifier;
			}
		};

		const onTouchMove = (event: TouchEvent) => {
			if (gTouchId === null) return;
			const touch = Array.from(event.touches).find((t) => t.identifier === gTouchId);
			if (!touch) return;
			const state = moveVerticalGesture(touch.clientX, touch.clientY);
			if (state === 'ignore') {
				gTouchId = null;
				return;
			}
			if (state === 'active' && event.cancelable) {
				event.preventDefault();
			}
		};

		const onTouchEnd = (event: TouchEvent) => {
			if (gTouchId === null) return;
			if (Array.from(event.changedTouches).some((t) => t.identifier === gTouchId)) {
				endVerticalGesture();
			}
		};

		const onPointerDown = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.button !== 0) return;
			if (beginVerticalGesture(event.clientX, event.clientY, event.target as HTMLElement | null)) {
				gPointerId = event.pointerId;
			}
		};

		const onWindowPointerMove = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.pointerId !== gPointerId) return;
			const state = moveVerticalGesture(event.clientX, event.clientY);
			if (state === 'ignore') gPointerId = -1;
		};

		const onWindowPointerUp = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.pointerId !== gPointerId) return;
			endVerticalGesture();
		};

		const onDragStart = (event: DragEvent) => {
			event.preventDefault();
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
		el.addEventListener('dragstart', onDragStart, { capture: true });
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
			el.removeEventListener('dragstart', onDragStart, true);
			el.removeEventListener('click', onClickCapture, true);
			window.removeEventListener('pointermove', onWindowPointerMove);
			window.removeEventListener('pointerup', onWindowPointerUp);
			window.removeEventListener('pointercancel', onWindowPointerUp);
		};
	});

	function onkeydown(event: KeyboardEvent) {
		if (expanded && event.key === 'Escape') {
			event.preventDefault();
			setExpanded(false);
		}
	}
</script>

<svelte:window {onkeydown} />

{#if threads.length > 0}
	<div class="rd-spacer" aria-hidden="true"></div>

	<div
		bind:this={scrimEl}
		class="rd-scrim"
		role="presentation"
		onclick={() => setExpanded(false)}
	></div>

	<section
		bind:this={sheetEl}
		class="rd-sheet"
		data-expanded={expanded ? 'true' : 'false'}
		role={expanded ? 'dialog' : 'region'}
		aria-modal={expanded ? 'true' : undefined}
		aria-label={m.home_recent_aria()}
	>
		<div bind:this={dragHeadEl} class="rd-drag-head">
			<button
				type="button"
				class="rd-handle-btn"
				aria-label={expanded ? 'Collapse recent chats' : 'Expand recent chats'}
				aria-expanded={expanded}
				onclick={toggleExpanded}
			>
				<span class="rd-handle" aria-hidden="true"></span>
			</button>

			<div class="rd-head-row">
				<button
					type="button"
					class="rd-title-btn"
					aria-expanded={expanded}
					onclick={toggleExpanded}
				>
					<span class="rd-title">{m.home_recent_title()}</span>
					<span class="rd-count">{threads.length}</span>
					<span bind:this={chevronEl} class="rd-chevron" aria-hidden="true">
						<Icon icon={ChevronUp} size={14} />
					</span>
				</button>

				<div class="rd-head-actions">
					{#if expanded}
						<button
							type="button"
							class="rd-close-btn"
							aria-label="Close recent drawer"
							onclick={() => setExpanded(false)}
						>
							<Icon icon={X} size={16} />
						</button>
					{:else}
						<a href="/chats" class="rd-all-link">{m.home_recent_all_crew()}</a>
					{/if}
				</div>
			</div>
		</div>

		<div class="rd-body">
			<div bind:this={peekRailEl} class="rd-cards-rail" inert={expanded}>
				{#each peekThreads as thread (thread.id)}
					<a href={thread.href} class="rd-card">
						<div class="rd-card-top">
							{#if thread.members && thread.members.length > 1}
								<span class="rd-stack" aria-hidden="true">
									{#each thread.members.slice(0, 3) as memberId, idx (`${memberId}-${idx}`)}
										<span class="rd-stack-item">
											<Mascot agent={memberId} size={16} live mood={thread.working ? 'thinking' : 'idle'} />
										</span>
									{/each}
								</span>
							{:else}
								<span class="rd-mascot" aria-hidden="true">
									<Mascot agent={thread.agent} size={20} live mood={thread.working ? 'thinking' : 'idle'} />
								</span>
							{/if}

							<span class="rd-card-title">{cardTitle(thread)}</span>

							<span class="rd-card-meta">
								{#if thread.updated}
									<span class="rd-time">{thread.updated}</span>
								{/if}
								{#if thread.working}
									<span class="rd-live-dot" aria-label="Working"></span>
								{/if}
							</span>
						</div>

						<p class="rd-card-preview">{cardSubtitle(thread)}</p>
					</a>
				{/each}
			</div>

			<div bind:this={expandedWrapEl} class="rd-expanded-wrap" inert={!expanded}>
				<div bind:this={listEl} class="rd-list">
					{#each threads as thread (thread.id)}
						<a href={thread.href} class="rd-row-card" onclick={() => setExpanded(false)}>
							<div class="rd-row-avatar" aria-hidden="true">
								{#if thread.members && thread.members.length > 1}
									<span class="rd-stack rd-stack-lg">
										{#each thread.members.slice(0, 3) as memberId, idx (`${memberId}-${idx}`)}
											<span class="rd-stack-item">
												<Mascot agent={memberId} size={20} live mood={thread.working ? 'thinking' : 'idle'} />
											</span>
										{/each}
									</span>
								{:else}
									<Mascot agent={thread.agent} size={32} live mood={thread.working ? 'thinking' : 'idle'} />
								{/if}
							</div>

							<div class="rd-row-body">
								<div class="rd-row-top">
									<span class="rd-row-title">{cardTitle(thread)}</span>
									{#if thread.pinned}
										<span class="rd-pin" aria-label="Pinned"><Icon icon={Pin} size={12} /></span>
									{/if}
									<span class="rd-row-meta">
										{#if thread.updated}
											<span class="rd-time">{thread.updated}</span>
										{/if}
										{#if thread.working}
											<span class="rd-live-dot" aria-label="Working"></span>
										{/if}
									</span>
								</div>
								<p class="rd-row-preview">{cardSubtitle(thread)}</p>
							</div>

							<span class="rd-row-arrow" aria-hidden="true"><Icon icon={ChevronRight} size={15} /></span>
						</a>
					{/each}
				</div>

				<div class="rd-sheet-foot">
					<a href="/chats" class="rd-foot-link" onclick={() => setExpanded(false)}>
						<span>{m.home_recent_all_crew()}</span>
						<Icon icon={ArrowUpRight} size={14} />
					</a>
				</div>
			</div>
		</div>
	</section>
{/if}

<style>
	.rd-spacer,
	.rd-scrim,
	.rd-sheet {
		display: none;
	}

	@media (max-width: 960px) {
		.rd-spacer {
			display: block;
			width: 100%;
			height: calc(172px + env(safe-area-inset-bottom, 0px));
			flex-shrink: 0;
			pointer-events: none;
		}

		.rd-scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 68;
			background: var(--nv-scrim);
			opacity: 0;
			visibility: hidden;
			pointer-events: none;
		}

		.rd-sheet {
			--rd-peek-h: calc(168px + env(safe-area-inset-bottom, 0px));
			display: flex;
			position: fixed;
			left: 62px;
			right: 8px;
			bottom: 0;
			z-index: 30;
			height: min(78dvh, 620px);
			flex-direction: column;
			border-radius: 22px 22px 0 0;
			border-top: 1px solid var(--nv-border);
			border-inline: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text);
			transform: translate3d(0, calc(100% - var(--rd-peek-h)), 0);
			contain: layout style;
		}

		.rd-sheet::after {
			content: '';
			position: absolute;
			inset-inline: -1px;
			top: 100%;
			height: 96px;
			background: var(--nv-surface);
			pointer-events: none;
		}
	}

	@media (max-width: 768px) {
		.rd-sheet {
			left: 0;
			right: 0;
			border-inline: 0;
		}
	}

	.rd-drag-head {
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		touch-action: none;
		user-select: none;
		-webkit-user-select: none;
	}

	.rd-handle-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		padding: 10px 0 6px;
		border: 0;
		background: transparent;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.rd-handle {
		display: block;
		width: 36px;
		height: 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.rd-head-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 0 16px 8px;
	}

	.rd-title-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 36px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.rd-title {
		font-size: 15px;
		font-weight: 600;
		letter-spacing: -0.015em;
		color: var(--nv-text);
	}

	.rd-count {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 20px;
		height: 20px;
		padding-inline: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-size: 11px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.rd-chevron {
		display: inline-flex;
		color: var(--nv-text-3);
	}

	.rd-head-actions {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.rd-close-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.rd-close-btn:active {
		transform: scale(0.94);
	}

	.rd-all-link {
		display: inline-flex;
		align-items: center;
		min-height: 34px;
		padding-inline: 8px;
		border-radius: var(--nv-r-pill);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		text-decoration: none;
		-webkit-tap-highlight-color: transparent;
	}

	.rd-body {
		position: relative;
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
	}

	.rd-cards-rail {
		display: flex;
		gap: 10px;
		overflow-x: auto;
		touch-action: pan-x;
		scrollbar-width: none;
		scroll-snap-type: x proximity;
		scroll-padding-inline: 16px;
		padding: 2px 16px calc(16px + env(safe-area-inset-bottom, 0px));
		flex-shrink: 0;
	}

	.rd-cards-rail::-webkit-scrollbar {
		display: none;
	}

	.rd-card {
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		gap: 7px;
		width: 236px;
		min-height: 78px;
		padding: 11px 12px;
		border-radius: 15px;
		border: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-surface-2) 64%, var(--nv-surface));
		color: var(--nv-text);
		text-decoration: none;
		flex-shrink: 0;
		scroll-snap-align: start;
		touch-action: pan-x;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.rd-card:active {
		background: var(--nv-surface-2);
		transform: scale(0.98);
	}

	.rd-card-top {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.rd-mascot {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
	}

	.rd-stack {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
	}

	.rd-stack-item {
		display: inline-flex;
	}

	.rd-stack-item + .rd-stack-item {
		margin-left: -6px;
	}

	.rd-stack-lg .rd-stack-item + .rd-stack-item {
		margin-left: -8px;
	}

	.rd-card-title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13.5px;
		font-weight: 600;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.rd-card-meta,
	.rd-row-meta {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		flex-shrink: 0;
	}

	.rd-time {
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.rd-live-dot {
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.rd-card-preview {
		margin: 0;
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.rd-expanded-wrap {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		opacity: 0;
		pointer-events: none;
		border-top: 1px solid var(--nv-border);
	}

	.rd-list {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		gap: 8px;
		overflow-y: auto;
		overscroll-behavior: contain;
		scrollbar-width: none;
		touch-action: pan-y;
		padding: 12px 16px;
	}

	.rd-list::-webkit-scrollbar {
		display: none;
	}

	.rd-row-card {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border-radius: 15px;
		border: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-surface-2) 55%, var(--nv-surface));
		color: var(--nv-text);
		text-decoration: none;
		touch-action: pan-y;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.rd-row-card:active {
		background: var(--nv-surface-2);
		transform: scale(0.985);
	}

	.rd-row-avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 34px;
		flex-shrink: 0;
	}

	.rd-row-body {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 3px;
	}

	.rd-row-top {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.rd-row-title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 14px;
		font-weight: 600;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.rd-pin {
		display: inline-flex;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.rd-row-preview {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.4;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.rd-row-arrow {
		display: inline-flex;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.rd-sheet-foot {
		padding: 10px 16px calc(14px + env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-surface);
		flex-shrink: 0;
	}

	.rd-foot-link {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		width: 100%;
		min-height: 44px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 600;
		text-decoration: none;
		-webkit-tap-highlight-color: transparent;
	}

	@media (max-width: 340px) {
		.rd-card {
			width: 212px;
		}
	}
</style>
