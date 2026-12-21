<script lang="ts">
	import { ArrowUpRight, Check, ChevronDown, Cpu } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Skeleton from '../primitives/Skeleton.svelte';

	export type ModelOption = {
		id: string;
		label: string;
		provider: string;
		badge: string;
		note: string;
		group: 'nomi' | 'byok';
	};

	export type ThinkingLevel = 'Low' | 'Medium' | 'High';

	export type ModelPickerLabels = {
		nomiCredits?: string;
		included?: string;
		yourKeys?: string;
		manage?: string;
		reasoning?: string;
		empty?: string;
		menuAria?: string;
		reasoningAria?: string;
		fallbackLabel?: string;
		levels?: Partial<Record<ThinkingLevel, string>>;
		hints?: Partial<Record<ThinkingLevel, string>>;
	};

	export const DEFAULT_MODELS: ModelOption[] = [
		{
			id: 'deepseek-v4',
			label: 'DeepSeek V4 Flash',
			provider: 'Nomi Credits',
			badge: 'Fast',
			note: 'Everyday chat & rapid app iterations',
			group: 'nomi',
		},
		{
			id: 'claude-sonnet',
			label: 'Claude Sonnet 4.5',
			provider: 'Nomi Credits',
			badge: 'Best for code',
			note: 'Complex multi-file builds & UI polish',
			group: 'nomi',
		},
		{
			id: 'gpt-5-mini',
			label: 'GPT-5 Mini',
			provider: 'OpenAI',
			badge: 'BYOK',
			note: 'Billed via your connected OpenAI key',
			group: 'byok',
		},
	];

	const LEVELS: ThinkingLevel[] = ['Low', 'Medium', 'High'];
	const THINK_NOTE: Record<ThinkingLevel, string> = {
		Low: 'Quick replies',
		Medium: 'Balanced speed',
		High: 'Deep reasoning',
	};

	type Props = {
		models?: ModelOption[];
		selectedModel?: string;
		selectedThinking?: ThinkingLevel;
		align?: 'start' | 'end';
		inline?: boolean;
		loading?: boolean;
		labels?: ModelPickerLabels;
		onSelectModel?: (id: string) => void;
		onSelectThinking?: (level: ThinkingLevel) => void;
		onManageKeys?: () => void;
	};

	let {
		models = DEFAULT_MODELS,
		selectedModel = $bindable('deepseek-v4'),
		selectedThinking = $bindable<ThinkingLevel>('High'),
		align = 'start',
		inline = false,
		loading = false,
		labels = {},
		onSelectModel,
		onSelectThinking,
		onManageKeys,
	}: Props = $props();

	let open = $state(false);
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

	function closeMenu() {
		dragPointerId = -1;
		dragTouchId = null;
		dragActive = false;
		dragOffset = 0;
		open = false;
	}

	function beginSheetDrag(clientX: number, clientY: number, target: HTMLElement | null): boolean {
		if (typeof window === 'undefined' || !window.matchMedia('(max-width: 640px)').matches) return false;
		if (!panelEl) return false;
		if (panelEl.scrollTop > 1 && !target?.closest('.mp-grab-hit')) return false;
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
			window.setTimeout(() => closeMenu(), reduced ? 140 : 230);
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
		if (!open || inline || !panelEl) return;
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

	const nomiModels = $derived(models.filter((m) => m.group === 'nomi'));
	const byokModels = $derived(models.filter((m) => m.group === 'byok'));
	const currentLabel = $derived(models.find((m) => m.id === selectedModel)?.label ?? models[0]?.label ?? labels.fallbackLabel ?? 'Model');
	const levelLabel = (level: ThinkingLevel) => labels.levels?.[level] ?? level;
	const levelHint = (level: ThinkingLevel) => labels.hints?.[level] ?? THINK_NOTE[level];

	$effect(() => {
		if (!open || inline) return;
		const onDown = (event: PointerEvent) => {
			const target = event.target as Node;
			if (wrapEl?.contains(target) || layerEl?.contains(target)) return;
			closeMenu();
		};
		const onKey = (event: KeyboardEvent) => {
			if (event.key === 'Escape') closeMenu();
		};
		document.addEventListener('pointerdown', onDown, true);
		document.addEventListener('keydown', onKey);
		return () => {
			document.removeEventListener('pointerdown', onDown, true);
			document.removeEventListener('keydown', onKey);
		};
	});

	function chooseModel(id: string) {
		selectedModel = id;
		onSelectModel?.(id);
		if (!inline) open = false;
	}

	function chooseThinking(level: ThinkingLevel) {
		selectedThinking = level;
		onSelectThinking?.(level);
	}
</script>

{#snippet menuPanel()}
	<div class="mp-section">
		<div class="mp-sec-head">
			<span>{labels.nomiCredits ?? 'Nomi Credits'}</span>
			<span class="mp-sec-sub">{labels.included ?? 'Included'}</span>
		</div>
		<div class="mp-list">
			{#if loading}
				<div class="mp-skel" role="status" aria-busy="true">
					<Skeleton shape="line" width="68%" height="12px" />
					<Skeleton shape="line" width="52%" height="12px" />
				</div>
			{:else if nomiModels.length === 0}
				<p class="mp-empty">{labels.empty ?? 'No models to choose from yet.'}</p>
			{/if}
			{#each nomiModels as item (item.id)}
				{@const chosen = selectedModel === item.id}
				<button
					type="button"
					role="menuitemradio"
					aria-checked={chosen}
					class="mp-row"
					data-active={chosen}
					onclick={() => chooseModel(item.id)}
				>
					<span class="mp-row-copy">
						<span class="mp-row-top">
							<span class="mp-row-name">{item.label}</span>
							{#if item.badge}<span class="mp-badge">{item.badge}</span>{/if}
						</span>
						{#if item.note}<span class="mp-row-note">{item.note}</span>{/if}
					</span>
					<span class="mp-check" aria-hidden="true">
						{#if chosen}<Icon icon={Check} size={14} />{/if}
					</span>
				</button>
			{/each}
		</div>
	</div>

	{#if byokModels.length > 0}
		<div class="mp-section mp-divided">
			<div class="mp-sec-head">
				<span>{labels.yourKeys ?? 'Your API keys'}</span>
				{#if onManageKeys}
					<button
						type="button"
						class="mp-manage"
						onclick={() => {
							open = false;
							onManageKeys?.();
						}}
					>
						<span>{labels.manage ?? 'Manage'}</span>
						<Icon icon={ArrowUpRight} size={12} />
					</button>
				{/if}
			</div>
			<div class="mp-list">
				{#each byokModels as item (item.id)}
					{@const chosen = selectedModel === item.id}
					<button
						type="button"
						role="menuitemradio"
						aria-checked={chosen}
						class="mp-row"
						data-active={chosen}
						onclick={() => chooseModel(item.id)}
					>
						<span class="mp-row-copy">
							<span class="mp-row-top">
								<span class="mp-row-name">{item.label}</span>
								<span class="mp-badge">{item.provider}</span>
							</span>
							{#if item.note}<span class="mp-row-note">{item.note}</span>{/if}
						</span>
						<span class="mp-check" aria-hidden="true">
							{#if chosen}<Icon icon={Check} size={14} />{/if}
						</span>
					</button>
				{/each}
			</div>
		</div>
	{/if}

	<div class="mp-think-tray">
		<div class="mp-think-head">
			<span class="mp-think-label">{labels.reasoning ?? 'Reasoning'}</span>
			<span class="mp-think-hint">{levelHint(selectedThinking)}</span>
		</div>
		<div class="mp-seg" role="radiogroup" aria-label={labels.reasoningAria ?? 'Reasoning depth'}>
			{#each LEVELS as level (level)}
				<button
					type="button"
					role="radio"
					aria-checked={selectedThinking === level}
					class="mp-seg-btn"
					data-active={selectedThinking === level}
					onclick={() => chooseThinking(level)}
				>
					{levelLabel(level)}
				</button>
			{/each}
		</div>
	</div>
{/snippet}

{#if inline}
	<div class="mp-card" role="menu" aria-label={labels.menuAria ?? 'Choose model and reasoning'}>
		{@render menuPanel()}
	</div>
{:else}
	<div bind:this={wrapEl} class="mp-wrap">
		<button
			type="button"
			class="mp-trigger"
			aria-expanded={open}
			aria-haspopup="menu"
			aria-busy={loading}
			onclick={() => (open = !open)}
		>
			<span class="mp-trigger-ic" aria-hidden="true"><Icon icon={Cpu} size={13} /></span>
			{#if loading && models.length === 0}
				<Skeleton shape="line" width="88px" height="12px" />
			{:else}
				<span class="mp-trigger-name">{currentLabel}</span>
			{/if}
			<span class="mp-trigger-think">{levelLabel(selectedThinking)}</span>
			<span class="mp-trigger-ic" aria-hidden="true"><Icon icon={ChevronDown} size={12} /></span>
		</button>

		{#if open}
			<div bind:this={layerEl} class="mp-layer" use:mobilePortal>
				<div
					bind:this={scrimEl}
					class="mp-scrim"
					role="presentation"
					onclick={(e) => {
						e.stopPropagation();
						closeMenu();
					}}
				></div>
				<div
					bind:this={panelEl}
					class="mp-pop"
					data-align={align}
					role="menu"
					tabindex="-1"
					aria-label={labels.menuAria ?? 'Choose model and reasoning'}
				>
					<div class="mp-grab-hit" aria-hidden="true">
						<span class="mp-grabber"></span>
					</div>
					{@render menuPanel()}
				</div>
			</div>
		{/if}
	</div>
{/if}

<style>
	.mp-wrap {
		position: relative;
		min-width: 0;
	}

	.mp-layer {
		display: contents;
	}

	.mp-trigger {
		display: inline-flex;
		max-width: 100%;
		align-items: center;
		gap: 6px;
		min-height: 34px;
		padding-inline: 8px 9px;
		border-radius: 8px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mp-trigger:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.mp-trigger:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.mp-trigger-ic {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
	}

	.mp-trigger-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mp-trigger-think {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-size: 11px;
		font-weight: 500;
		flex-shrink: 0;
	}

	.mp-card,
	.mp-pop {
		display: flex;
		width: 316px;
		max-width: 100%;
		flex-direction: column;
		overflow: hidden;
		border-radius: 16px;
		border: 1px solid transparent;
		background: var(--nv-elevated);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
	}

	.mp-pop {
		position: absolute;
		max-width: calc(100vw - 20px);
		bottom: calc(100% + 10px);
		inset-inline-start: 0;
		z-index: 40;
		overscroll-behavior: contain;
		transform-origin: bottom left;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out);
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.mp-pop {
				opacity: 0;
				transform: scale(0.96) translateY(4px);
			}
		}
	}

	.mp-pop[data-align='end'] {
		inset-inline-start: auto;
		inset-inline-end: 0;
		transform-origin: bottom right;
	}

	.mp-section {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 8px 8px;
	}

	.mp-divided {
		border-top: 1px solid var(--nv-border);
	}

	.mp-sec-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-inline: 8px;
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
		letter-spacing: 0.03em;
		color: var(--nv-text-3);
	}

	.mp-sec-sub {
		font-weight: 500;
		color: var(--nv-accent-text);
	}

	.mp-manage {
		display: inline-flex;
		align-items: center;
		gap: 3px;
		border: 0;
		padding: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 500;
		cursor: pointer;
	}

	.mp-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.mp-skel {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 8px 10px;
	}

	.mp-empty {
		margin: 0;
		padding: 8px 10px;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.mp-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		width: 100%;
		padding: 8px 10px;
		border-radius: 10px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mp-row:active {
		transform: scale(0.985);
	}

	@media (hover: hover) and (pointer: fine) {
		.mp-row:hover {
			background: var(--nv-surface-hover);
		}
	}

	.mp-row[data-active='true'] {
		background: var(--nv-surface-2);
		border-color: var(--nv-border);
		box-shadow: var(--nv-specular);
	}

	.mp-row-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mp-row-top {
		display: flex;
		align-items: center;
		gap: 7px;
	}

	.mp-row-name {
		font-size: 13px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.mp-badge {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-bg);
		border: 1px solid var(--nv-border);
		font-size: 10.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.mp-row-note {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.mp-check {
		display: inline-flex;
		width: 18px;
		height: 18px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		color: var(--nv-accent-text);
	}

	.mp-think-tray {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px 12px 12px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.mp-think-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 11.5px;
	}

	.mp-think-label {
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-2);
	}

	.mp-think-hint {
		color: var(--nv-text-3);
	}

	.mp-seg {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 3px;
		padding: 3px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.mp-seg-btn {
		height: 28px;
		border-radius: 7px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mp-seg-btn:active {
		transform: scale(0.97);
	}

	.mp-seg-btn[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		box-shadow: var(--nv-specular);
	}

	.mp-scrim,
	.mp-grab-hit {
		display: none;
	}

	@media (max-width: 640px) {
		.mp-wrap {
			flex: 0 1 auto;
			max-width: 100%;
		}

		.mp-trigger {
			min-width: 0;
			min-height: 32px;
			padding-inline: 9px 7px;
			gap: 4px;
			border-radius: var(--nv-r-pill);
			border-color: var(--nv-border);
			background: color-mix(in oklab, var(--nv-surface-2) 72%, transparent);
			font-size: 12px;
		}

		.mp-trigger-think {
			display: none;
		}

		.mp-section {
			gap: 8px;
			padding: 8px 14px 12px;
		}

		.mp-sec-head {
			padding-inline: 2px;
			font-size: 12px;
			letter-spacing: 0.01em;
		}

		.mp-row {
			min-height: 52px;
			padding: 11px 12px;
			border-radius: 12px;
		}

		.mp-row-name {
			font-size: 14.5px;
			line-height: 1.25;
		}

		.mp-row-note {
			font-size: 12.5px;
			line-height: 1.35;
			color: var(--nv-text-2);
		}

		.mp-think-tray {
			padding: 12px 14px 14px;
			gap: 10px;
		}

		.mp-think-head {
			font-size: 13px;
		}

		.mp-seg-btn {
			min-height: 44px;
			font-size: 13.5px;
		}

		.mp-scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 75;
			background: oklch(0 0 0 / 0.44);
			backdrop-filter: blur(4px);
			transition: opacity var(--nv-dur-base) var(--nv-ease-out);
		}

		.mp-grab-hit {
			display: flex;
			justify-content: center;
			padding: 10px 0 6px;
			touch-action: none;
			flex-shrink: 0;
		}

		.mp-grabber {
			display: block;
			width: 36px;
			height: 4px;
			border-radius: 999px;
			background: var(--nv-border-strong);
		}

		.mp-pop,
		.mp-pop[data-align='end'] {
			position: fixed;
			top: auto;
			bottom: 0;
			inset-inline: 0;
			z-index: 80;
			width: auto;
			max-width: none;
			max-height: 82dvh;
			overflow-y: auto;
			overscroll-behavior: contain;
			touch-action: pan-y;
			border-radius: 22px 22px 0 0;
			border-bottom: 0;
			border-top: 1px solid var(--nv-border-strong);
			padding-bottom: env(safe-area-inset-bottom, 0px);
			transition: transform 280ms var(--nv-ease-drawer);
		}

		@media (prefers-reduced-motion: no-preference) {
			@starting-style {
				.mp-scrim {
					opacity: 0;
				}

				.mp-pop,
				.mp-pop[data-align='end'] {
					opacity: 1;
					transform: translate3d(0, 100%, 0);
				}
			}
		}
	}
</style>
