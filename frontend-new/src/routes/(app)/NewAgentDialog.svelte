<script lang="ts">
	import { Check, X } from '@lucide/svelte';
	import { goto, invalidate } from '$app/navigation';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { isAgentShape, isAgentTone, type AgentShapeName, type AgentTone } from '$lib/agentShapes';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { toasts } from '$lib/toasts';

	type Props = {
		open: boolean;
		onclose: () => void;
	};

	let { open = $bindable(false), onclose }: Props = $props();

	const COLOR_OPTIONS: { id: AgentTone; label: string }[] = [
		{ id: 'glow', label: 'Mint' },
		{ id: 'dusk', label: 'Lavender' },
		{ id: 'ember', label: 'Coral' },
		{ id: 'citrus', label: 'Amber' },
		{ id: 'bloom', label: 'Rose' },
		{ id: 'sky', label: 'Sky' },
		{ id: 'tide', label: 'Teal' },
		{ id: 'slate', label: 'Slate' },
	];

	const SHAPE_OPTIONS: { id: AgentShapeName; label: string; motion: string }[] = [
		{ id: 'cookie9', label: 'Cookie', motion: 'wobble' },
		{ id: 'clover4', label: 'Clover', motion: 'bounce' },
		{ id: 'flower5', label: 'Flower', motion: 'orbit' },
		{ id: 'sunny8', label: 'Sunny', motion: 'pulse' },
		{ id: 'clover3', label: 'Blob', motion: 'wobble' },
		{ id: 'puffy7', label: 'Cloud', motion: 'bounce' },
		{ id: 'burst16', label: 'Starburst', motion: 'spin' },
		{ id: 'wave10', label: 'Wave', motion: 'orbit' },
		{ id: 'soft-square', label: 'Squircle', motion: 'wobble' },
		{ id: 'cookie6', label: 'Pebble', motion: 'pulse' },
		{ id: 'sunny12', label: 'Sunburst', motion: 'spin' },
	];

	type ServerTemplate = {
		key: string;
		name: string;
		role: string;
		soul?: string;
		shape?: string;
		tone?: string;
	};

	const FALLBACK_SUGGESTIONS: {
		key?: string;
		job: string;
		name: string;
		soul?: string;
		shape?: AgentShapeName;
		tone?: AgentTone;
	}[] = [
		{ job: 'Keep my inbox at zero and draft quick replies', name: 'Inbox Helper', shape: 'clover4', tone: 'sky' },
		{ job: 'Chase unpaid invoices and send gentle payment reminders', name: 'Invoice Chaser', shape: 'sunny8', tone: 'ember' },
		{ job: 'Prep my meetings with quick agendas and notes', name: 'Meeting Prep', shape: 'flower5', tone: 'dusk' },
	];

	let step = $state<1 | 2>(1);
	let job = $state('');
	let name = $state('');
	let templateSoul = $state('');
	let selectedTemplateKey = $state<string | undefined>(undefined);
	let templates = $state<ServerTemplate[]>([]);
	let templatesLoaded = $state(false);
	let shape = $state<AgentShapeName>('clover4');
	let tone = $state<AgentTone>('glow');
	let pickedColor = $state(false);
	let busy = $state(false);
	let errorText = $state<string | null>(null);
	let jobInput = $state<HTMLTextAreaElement>();
	let nameInput = $state<HTMLInputElement>();
	let backdropEl = $state<HTMLDivElement>();
	let dialogEl = $state<HTMLDivElement>();
	let bodyEl = $state<HTMLDivElement>();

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

	const suggestions = $derived(
		templates.length > 0
			? templates.slice(0, 4).map((t) => ({
					key: t.key,
					job: t.role,
					name: t.name,
					soul: t.soul,
					shape: isAgentShape(t.shape) ? t.shape : undefined,
					tone: isAgentTone(t.tone) ? t.tone : undefined,
				}))
			: FALLBACK_SUGGESTIONS,
	);

	const activeMotion = $derived(SHAPE_OPTIONS.find((s) => s.id === shape)?.motion ?? 'wobble');
	const previewTone = $derived<AgentTone>(step === 1 && !pickedColor ? 'slate' : tone);
	const previewName = $derived(step === 1 ? 'Your new crew' : name.trim() || 'Your new crew');
	const showPreviewRole = $derived(
		Boolean(job.trim()) && job.trim().toLowerCase() !== previewName.toLowerCase(),
	);

	$effect(() => {
		if (open) {
			step = 1;
			errorText = null;
			const isMobile = typeof window !== 'undefined' && window.matchMedia('(max-width: 640px)').matches;
			if (!isMobile) {
				requestAnimationFrame(() => jobInput?.focus());
			}
			if (!templatesLoaded) {
				templatesLoaded = true;
				void fetch('/crew')
					.then((res) => (res.ok ? res.json() : null))
					.then((data: { templates?: ServerTemplate[] } | null) => {
						if (data?.templates?.length) templates = data.templates;
					})
					.catch(() => undefined);
			}
		}
	});

	function resetDragStyles() {
		if (dialogEl) {
			dialogEl.style.transition = '';
			dialogEl.style.transform = '';
		}
		if (backdropEl) {
			backdropEl.style.transition = '';
			backdropEl.style.opacity = '';
			backdropEl.style.pointerEvents = '';
		}
		dragPointerId = -1;
		dragTouchId = null;
		dragActive = false;
		dragOffset = 0;
	}

	function isSheetViewport(): boolean {
		return typeof window !== 'undefined' && window.matchMedia('(max-width: 640px)').matches;
	}

	function beginSheetDrag(clientX: number, clientY: number, target: HTMLElement | null): boolean {
		if (!isSheetViewport() || !dialogEl || !target || busy) return false;
		if (target.closest('input, textarea, select, [data-swipe-ignore]')) return false;
		const onHandle = Boolean(target.closest('.nad-grab-hit, .nad-preview'));
		if (!onHandle) {
			const shapesScroller = target.closest('.nad-shapes-scroll');
			if (shapesScroller && shapesScroller.scrollTop > 1) return false;
			if (bodyEl && bodyEl.scrollTop > 1) return false;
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
		if (!dialogEl) return 'cancel';
		const dx = clientX - dragStartX;
		const rawDy = clientY - dragStartY;
		if (!dragActive) {
			if (Math.hypot(dx, rawDy) < 7) return 'pending';
			if (Math.abs(dx) > Math.abs(rawDy) * 1.15) return 'cancel';
			const onHandle = Boolean(target?.closest('.nad-grab-hit, .nad-preview'));
			const scrollHost = target?.closest('.nad-shapes-scroll') ?? bodyEl;
			if (rawDy < 0 && !onHandle && scrollHost && scrollHost.scrollHeight > scrollHost.clientHeight + 2) return 'cancel';
			dragActive = true;
			dragLockY = rawDy;
			dialogEl.style.transition = 'none';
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
		dialogEl.style.transform = `translate3d(0, ${dy.toFixed(2)}px, 0)`;
		if (backdropEl) {
			const h = Math.max(dialogEl.offsetHeight, 1);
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
		if (!wasActive || !dialogEl) return;

		suppressClickUntil = performance.now() + 250;
		const h = Math.max(dialogEl.offsetHeight, 1);
		const shouldDismiss = dragOffset > h * 0.28 || (dragOffset > 24 && dragVel > 380);
		const reduced = typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const dur = reduced ? '140ms' : '240ms';

		if (shouldDismiss) {
			dialogEl.style.transition = `transform ${dur} var(--nv-ease-drawer)`;
			dialogEl.style.transform = 'translate3d(0, 100%, 0)';
			if (backdropEl) {
				backdropEl.style.transition = `opacity ${dur} ease-out`;
				backdropEl.style.opacity = '0';
				backdropEl.style.pointerEvents = 'none';
			}
			window.setTimeout(() => close(), reduced ? 140 : 230);
		} else {
			dialogEl.style.transition = `transform ${dur} var(--nv-ease-drawer)`;
			dialogEl.style.transform = 'translate3d(0, 0, 0)';
			if (backdropEl) {
				backdropEl.style.transition = `opacity ${dur} ease-out`;
				backdropEl.style.opacity = '1';
			}
		}
	}

	$effect(() => {
		if (!open || !dialogEl) return;
		const el = dialogEl;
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

	function suggestNameFromJob(text: string): string {
		const cleaned = text.trim();
		const preset = suggestions.find((s) => s.job.toLowerCase() === cleaned.toLowerCase());
		if (preset) return preset.name;
		const words = cleaned
			.replace(/[^a-zA-Z0-9\s]/g, ' ')
			.split(/\s+/)
			.filter((w) => w.length > 2 && !['the', 'and', 'for', 'with', 'that', 'this', 'help', 'keep'].includes(w.toLowerCase()))
			.slice(0, 2)
			.map((w) => w.charAt(0).toUpperCase() + w.slice(1).toLowerCase());
		return words.length > 0 ? words.join(' ') : 'My Crew';
	}

	function goNext() {
		if (!job.trim()) return;
		errorText = null;
		if (!name.trim()) {
			name = suggestNameFromJob(job);
		}
		pickedColor = true;
		step = 2;
		if (!isSheetViewport()) {
			requestAnimationFrame(() => nameInput?.focus());
		}
	}

	function pickSuggestion(item: (typeof suggestions)[number]) {
		job = item.job;
		name = item.name;
		templateSoul = item.soul ?? '';
		selectedTemplateKey = item.key;
		if (item.shape) shape = item.shape;
		if (item.tone) tone = item.tone;
		errorText = null;
	}

	function resetForm() {
		job = '';
		name = '';
		templateSoul = '';
		selectedTemplateKey = undefined;
		shape = 'clover4';
		tone = 'glow';
		pickedColor = false;
		step = 1;
		errorText = null;
	}

	function close() {
		if (busy) return;
		resetDragStyles();
		open = false;
		resetForm();
		onclose();
	}

	async function createAgent() {
		if (busy || !name.trim() || !job.trim()) return;
		busy = true;
		errorText = null;
		const response = await fetch('/crew', {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({
				...(selectedTemplateKey ? { template: selectedTemplateKey } : {}),
				name: name.trim(),
				role: job.trim(),
				soul: templateSoul.trim() || job.trim(),
				shape,
				tone,
				motion: activeMotion,
			}),
		}).catch(() => null);
		busy = false;
		if (!response) {
			errorText = "Couldn't reach Nomi right now. Check your connection and try again.";
			return;
		}
		const payload = (await response.json().catch(() => null)) as { name?: string; error?: string } | null;
		if (!response.ok) {
			errorText = payload?.error ?? "Couldn't create that crew right now. Please try again.";
			return;
		}
		const createdName = payload?.name ?? name.trim();
		await invalidate('app:shell');
		toasts.show({ kind: 'success', title: `${createdName} joined your crew` });
		open = false;
		resetForm();
		onclose();
		void goto(`/chat/new?agent=${encodeURIComponent(createdName)}`);
	}

	function onkeydown(event: KeyboardEvent) {
		if (!open) return;
		if (event.key === 'Escape') {
			event.preventDefault();
			close();
		}
	}
</script>

<svelte:window {onkeydown} />

{#if open}
	<div
		bind:this={backdropEl}
		class="nad-backdrop"
		role="presentation"
		onclick={(event) => {
			if (event.target === event.currentTarget) {
				event.stopPropagation();
				close();
			}
		}}
	>
		<div
			bind:this={dialogEl}
			class="nad-dialog"
			role="dialog"
			aria-modal="true"
			aria-labelledby="nad-title"
			tabindex="-1"
			onclick={(event) => event.stopPropagation()}
			onkeydown={(event) => event.stopPropagation()}
		>
			<div class="nad-grab-hit" aria-hidden="true">
				<span class="nad-grab"></span>
			</div>
			<button type="button" class="nad-close" aria-label="Close" onclick={close}>
				<Icon icon={X} size={16} />
			</button>

			<div class="nad-stage">
				<div class="nad-preview">
					<div class="nad-mascot">
						<Mascot agent="nomi" {shape} tone={previewTone} size={96} live mood={busy ? 'thinking' : 'idle'} />
					</div>
					<div class="nad-preview-copy">
						<p class="nad-preview-name">{previewName}</p>
						<p class="nad-step-text">Step {step} of 2</p>
						{#if showPreviewRole}
							<p class="nad-preview-role">{job.trim()}</p>
						{/if}
						<div class="nad-steps" aria-hidden="true">
							<span class="nad-step-bar" data-active={step === 1}></span>
							<span class="nad-step-bar" data-active={step === 2}></span>
						</div>
					</div>
				</div>

				<div bind:this={bodyEl} class="nad-body" data-step={step}>
					{#if step === 1}
						<div class="nad-step-center">
							<h2 id="nad-title" class="nad-title">What’s the job?</h2>
							<textarea
								bind:this={jobInput}
								bind:value={job}
								oninput={() => {
									selectedTemplateKey = undefined;
									templateSoul = '';
								}}
								rows="4"
								placeholder="Describe what this crew should help you with…"
								class="nad-textarea outline-none"
								onkeydown={(event) => {
									if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
										event.preventDefault();
										goNext();
									}
								}}
							></textarea>

							<div class="nad-pills">
								{#each suggestions as item (item.name)}
									{@const active = job.trim().toLowerCase() === item.job.trim().toLowerCase()}
									<button
										type="button"
										class="nad-pill"
										data-active={active}
										onclick={() => pickSuggestion(item)}
									>
										{item.key ? item.name : item.job.split(' and ')[0]}
									</button>
								{/each}
							</div>
						</div>

						<div class="nad-footer">
							<button type="button" class="nad-primary" disabled={!job.trim()} onclick={goNext}>
								<span>Next</span>
							</button>
						</div>
					{:else}
						<h2 id="nad-title" class="nad-title">Give it a name and a look</h2>

						<input
							bind:this={nameInput}
							bind:value={name}
							type="text"
							maxlength="32"
							aria-label="Name"
							placeholder="e.g. Invoice Chaser"
							class="nad-input outline-none"
							onkeydown={(event) => {
								if (event.key === 'Enter') {
									event.preventDefault();
									void createAgent();
								}
							}}
						/>

						<div class="nad-colors" role="radiogroup" aria-label="Crew color">
							{#each COLOR_OPTIONS as col (col.id)}
								<button
									type="button"
									role="radio"
									aria-checked={tone === col.id}
									aria-label={col.label}
									title={col.label}
									class="nad-color-btn"
									data-active={tone === col.id}
									onclick={() => {
										tone = col.id;
										pickedColor = true;
									}}
								>
									<span class="nad-color-mascot">
										<Mascot agent="nomi" {shape} tone={col.id} size={32} live={false} />
									</span>
								</button>
							{/each}
						</div>

						<div class="nad-shapes-scroll" data-nv-scroll>
							<div class="nad-shapes-grid" role="radiogroup" aria-label="Crew shape">
								{#each SHAPE_OPTIONS as opt (opt.id)}
									<button
										type="button"
										role="radio"
										aria-checked={shape === opt.id}
										aria-label={opt.label}
										class="nad-shape-card"
										data-active={shape === opt.id}
										onclick={() => (shape = opt.id)}
									>
										<span class="nad-shape-preview">
											<Mascot agent="nomi" shape={opt.id} {tone} size={32} live={false} />
										</span>
										<span class="nad-shape-label">{opt.label}</span>
									</button>
								{/each}
							</div>
						</div>

						{#if errorText}
							<p class="nad-error" role="alert">{errorText}</p>
						{/if}

						<div class="nad-footer nad-footer-two">
							<button type="button" class="nad-back" disabled={busy} onclick={() => (step = 1)}>
								Back
							</button>
							<button
								type="button"
								class="nad-primary"
								disabled={busy || !name.trim() || !job.trim()}
								onclick={() => void createAgent()}
							>
								{#if busy}
									<span>Creating…</span>
								{:else}
									<Icon icon={Check} size={15} />
									<span>Make it</span>
								{/if}
							</button>
						</div>
					{/if}
				</div>
			</div>
		</div>
	</div>
{/if}

<style>
	.nad-backdrop {
		position: fixed;
		inset: 0;
		z-index: 90;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 16px;
		background: oklch(0 0 0 / 0.48);
		backdrop-filter: blur(6px);
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.nad-dialog {
		position: relative;
		width: 100%;
		max-width: 800px;
		max-height: calc(100dvh - 32px);
		border-radius: 24px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		overflow: hidden;
		container-type: inline-size;
		transition: opacity var(--nv-dur-menu) var(--nv-ease-out), transform var(--nv-dur-menu) var(--nv-ease-out);
	}

	.nad-grab-hit {
		display: none;
	}

	.nad-grab {
		display: block;
		width: 36px;
		height: 4px;
		border-radius: 999px;
		background: var(--nv-border-strong);
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.nad-backdrop {
				opacity: 0;
			}

			.nad-dialog {
				opacity: 0;
				transform: translateY(8px) scale(0.98);
			}
		}
	}

	@media (max-width: 640px) and (prefers-reduced-motion: no-preference) {
		@starting-style {
			.nad-dialog {
				opacity: 1;
				transform: translate3d(0, 100%, 0);
			}
		}
	}

	.nad-close {
		position: absolute;
		top: 14px;
		inset-inline-end: 14px;
		z-index: 2;
		width: 32px;
		height: 32px;
		border-radius: 999px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.nad-close:active {
		transform: scale(0.94);
	}

	@media (hover: hover) and (pointer: fine) {
		.nad-close:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.nad-stage {
		display: grid;
		grid-template-columns: 280px minmax(0, 1fr);
		min-height: 540px;
	}

	.nad-preview {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 14px;
		padding: 36px 28px;
		background: var(--nv-rail);
		border-inline-end: 1px solid var(--nv-border);
		text-align: center;
	}

	.nad-preview-copy {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		min-width: 0;
		max-width: 100%;
	}

	.nad-mascot {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 128px;
		height: 128px;
		transform: scale(1.22);
		transform-origin: center;
	}

	.nad-preview-name {
		margin: 0;
		font-size: 18px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nad-step-text {
		display: none;
		margin: 0;
		font-size: 12.5px;
		line-height: 1.35;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.nad-preview-role {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
		display: -webkit-box;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.nad-steps {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		margin-top: 6px;
	}

	.nad-step-bar {
		width: 24px;
		height: 3.5px;
		border-radius: 999px;
		background: var(--nv-border-strong);
		transition: background var(--nv-dur-fast) ease;
	}

	.nad-step-bar[data-active='true'] {
		background: var(--nv-text);
	}

	.nad-body {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 32px 28px 24px;
		min-width: 0;
	}

	.nad-body[data-step='1'] {
		display: grid;
		grid-template-rows: 1fr auto 1fr;
		gap: 0;
	}

	.nad-step-center {
		grid-row: 2;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.nad-body[data-step='1'] .nad-footer {
		grid-row: 3;
		align-self: end;
		margin-top: 0;
	}

	.nad-title {
		margin: 0;
		font-size: 23px;
		font-weight: 600;
		letter-spacing: -0.025em;
		color: var(--nv-text);
		padding-right: 26px;
	}

	.nad-textarea,
	.nad-input {
		width: 100%;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		padding: 12px 14px;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
		font-family: inherit;
		resize: none;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.nad-textarea:focus,
	.nad-input:focus {
		border-color: var(--nv-border-strong);
	}

	.nad-textarea::placeholder,
	.nad-input::placeholder {
		color: var(--nv-text-3);
	}

	.nad-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.nad-pill {
		padding: 7px 13px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.nad-pill:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
			border-color: var(--nv-border-strong);
		}
	}

	.nad-pill[data-active='true'] {
		background: var(--nv-accent-soft);
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
		color: var(--nv-accent-text);
	}

	.nad-colors {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.nad-color-btn {
		width: 40px;
		height: 40px;
		border-radius: 999px;
		border: 1.5px solid transparent;
		background: transparent;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.nad-color-mascot {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		transform: scale(0.82);
	}

	@media (hover: hover) and (pointer: fine) {
		.nad-color-btn:hover {
			background: var(--nv-surface-2);
		}
	}

	.nad-color-btn[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		box-shadow: 0 0 0 2px color-mix(in oklab, var(--nv-accent) 18%, transparent);
	}

	.nad-color-btn:active {
		transform: scale(0.92);
	}

	.nad-shapes-scroll {
		padding: 2px;
		margin: -2px;
	}

	.nad-shapes-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 9px;
	}

	.nad-shape-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 7px;
		padding: 13px 6px 10px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.nad-shape-card:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.nad-shape-card[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		box-shadow: 0 0 0 1px color-mix(in oklab, var(--nv-accent) 32%, transparent);
	}

	.nad-shape-card:active {
		transform: scale(0.96);
	}

	.nad-shape-preview {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 40px;
		transform: scale(1.16);
	}

	.nad-shape-label {
		font-size: 12px;
		font-weight: 500;
		line-height: 1.2;
		white-space: nowrap;
	}

	.nad-error {
		margin: 0;
		padding: 9px 12px;
		border-radius: 10px;
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
		font-size: 13px;
		line-height: 1.4;
	}

	.nad-footer {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		margin-top: auto;
		padding-top: 6px;
	}

	.nad-footer-two {
		justify-content: space-between;
	}

	.nad-back {
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13.5px;
		font-weight: 500;
		padding: 8px 12px;
		border-radius: 999px;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.nad-back:hover:not(:disabled) {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.nad-primary {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 40px;
		padding: 0 20px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13.5px;
		font-weight: 600;
		cursor: pointer;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.nad-primary:hover:not(:disabled) {
			opacity: 0.92;
		}
	}

	.nad-primary:disabled {
		opacity: 0.4;
		cursor: default;
	}

	.nad-primary:active:not(:disabled) {
		transform: scale(0.97);
	}

	@container (max-width: 560px) {
		.nad-stage {
			grid-template-columns: 1fr;
			min-height: 0;
		}

		.nad-preview {
			flex-direction: row;
			justify-content: flex-start;
			text-align: start;
			padding: 16px 48px 16px 18px;
			border-inline-end: 0;
			border-bottom: 1px solid var(--nv-border);
			gap: 12px;
		}

		.nad-preview-copy {
			align-items: flex-start;
		}

		.nad-mascot {
			width: 44px;
			height: 44px;
			transform: none;
			flex-shrink: 0;
		}

		.nad-mascot > :global(*) {
			transform: scale(0.42);
			transform-origin: center;
		}

		.nad-preview-role {
			display: none;
		}

		.nad-body {
			padding: 20px 18px 18px;
		}

		.nad-body[data-step='1'] {
			display: flex;
			flex-direction: column;
			gap: 14px;
		}

		.nad-body[data-step='1'] .nad-footer {
			grid-row: auto;
			align-self: stretch;
			width: 100%;
		}

		.nad-step-center {
			margin: 0;
		}

		.nad-shapes-scroll {
			max-height: 240px;
			overflow-y: auto;
			overscroll-behavior: contain;
		}

		.nad-shapes-grid {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.nad-footer {
			display: grid;
			grid-template-columns: 1fr;
			width: 100%;
		}

		.nad-footer-two {
			grid-template-columns: 1fr 1fr;
		}

		.nad-primary {
			width: 100%;
			min-height: 44px;
		}
	}

	@media (max-width: 640px) {
		.nad-backdrop {
			align-items: flex-end;
			padding: 0;
			background: oklch(0 0 0 / 0.44);
			backdrop-filter: blur(4px);
		}

		.nad-dialog {
			display: flex;
			flex-direction: column;
			max-width: 100%;
			max-height: 92dvh;
			border-radius: 22px 22px 0 0;
			border-inline: 0;
			border-bottom: 0;
			border-top: 1px solid var(--nv-border-strong);
			touch-action: pan-y;
			transition: transform 280ms var(--nv-ease-drawer);
		}

		.nad-grab-hit {
			display: flex;
			justify-content: center;
			padding: 10px 0 4px;
			flex-shrink: 0;
			touch-action: none;
		}

		.nad-close {
			top: 25px;
			inset-inline-end: 16px;
			width: 36px;
			height: 36px;
			background: var(--nv-surface-2);
			color: var(--nv-text-2);
		}

		.nad-stage {
			display: flex;
			flex-direction: column;
			min-height: 0;
			flex: 1;
		}

		.nad-preview {
			flex-direction: row;
			justify-content: flex-start;
			align-items: center;
			text-align: start;
			padding: 6px 60px 14px 16px;
			background: var(--nv-elevated);
			border-inline-end: 0;
			border-bottom: 1px solid var(--nv-border);
			gap: 12px;
			flex-shrink: 0;
		}

		.nad-mascot {
			width: 42px;
			height: 42px;
			border-radius: 12px;
			border: 1px solid var(--nv-border);
			background: var(--nv-surface-2);
			transform: none;
			flex-shrink: 0;
		}

		.nad-mascot > :global(*) {
			transform: scale(0.38);
			transform-origin: center;
		}

		.nad-preview-copy {
			align-items: flex-start;
			gap: 2px;
		}

		.nad-preview-name {
			font-size: 15.5px;
			line-height: 1.25;
		}

		.nad-step-text {
			display: block;
		}

		.nad-preview-role,
		.nad-steps {
			display: none;
		}

		.nad-body {
			padding: 16px 16px calc(16px + env(safe-area-inset-bottom, 0px));
			gap: 14px;
			overflow-y: auto;
			overscroll-behavior: contain;
		}

		.nad-body[data-step='1'] {
			display: flex;
			flex-direction: column;
			gap: 16px;
		}

		.nad-body[data-step='1'] .nad-footer {
			grid-row: auto;
			align-self: stretch;
			width: 100%;
		}

		.nad-step-center {
			gap: 12px;
			margin: 0;
		}

		.nad-title {
			font-size: 19px;
			line-height: 1.25;
			padding-right: 0;
		}

		.nad-textarea,
		.nad-input {
			font-size: 16px;
			line-height: 1.45;
			padding: 12px 14px;
			border-color: var(--nv-input-border);
		}

		.nad-pill {
			min-height: 36px;
			padding: 0 13px;
			font-size: 13px;
			line-height: 1.2;
		}

		.nad-colors {
			display: grid;
			grid-template-columns: repeat(8, minmax(0, 1fr));
			gap: 4px;
			width: 100%;
		}

		.nad-color-btn {
			width: 100%;
			max-width: 42px;
			height: auto;
			aspect-ratio: 1;
			justify-self: center;
		}

		.nad-color-mascot {
			transform: scale(0.76);
		}

		.nad-shapes-scroll {
			max-height: 220px;
			overflow-y: auto;
			overscroll-behavior: contain;
		}

		.nad-shapes-grid {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.nad-footer {
			display: grid;
			grid-template-columns: 1fr;
			width: 100%;
			padding-top: 4px;
		}

		.nad-footer-two {
			grid-template-columns: 1fr 1fr;
			gap: 10px;
		}

		.nad-back {
			width: 100%;
			min-height: 46px;
			border-radius: 14px;
			border: 1px solid var(--nv-border-strong);
			background: var(--nv-surface-2);
			color: var(--nv-text);
			font-size: 15px;
		}

		.nad-primary {
			width: 100%;
			min-height: 46px;
			border-radius: 14px;
			font-size: 15px;
		}
	}

	@media (max-width: 350px) {
		.nad-colors {
			grid-template-columns: repeat(4, minmax(0, 1fr));
			gap: 8px;
		}
	}
</style>
