<script lang="ts" module>
	export type V4DislikeReason = 'inaccurate' | 'ignored' | 'wrong_crew' | 'too_long' | 'outdated' | 'unsafe' | 'other';
	export type V4RegenerateStyle = 'again' | 'shorter' | 'longer' | 'list';
	export type V4Dislike = { reasons: V4DislikeReason[]; note: string; includeChat: boolean };
</script>

<script lang="ts">
	import { tick } from 'svelte';
	import { Check, Copy, Cpu, List, Maximize2, Minimize2, RefreshCw, Share2, Sparkles, ThumbsDown, ThumbsUp, X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	export type V4RegenModel = { key: string; label: string; source: string };

	type Props = {
		text: string;
		meta?: string;
		feedback?: 'liked' | 'disliked' | null;
		otherModels?: V4RegenModel[];
		onfeedback: (rating: 'up' | 'down' | null) => Promise<boolean>;
		ondislike: (dislike: V4Dislike) => Promise<boolean>;
		onregenerate?: (style: V4RegenerateStyle) => void;
		onregenerateWith?: (modelKey: string) => void;
		onshare?: () => void;
	};

	let { text, meta, feedback = null, otherModels = [], onfeedback, ondislike, onregenerate, onregenerateWith, onshare }: Props = $props();

	const id = $props.id();
	const REASONS: { key: V4DislikeReason; label: () => string }[] = [
		{ key: 'inaccurate', label: m.dislike_inaccurate },
		{ key: 'ignored', label: m.dislike_ignored },
		{ key: 'wrong_crew', label: m.dislike_wrong_crew },
		{ key: 'too_long', label: m.dislike_too_long },
		{ key: 'outdated', label: m.dislike_outdated },
		{ key: 'unsafe', label: m.dislike_unsafe },
		{ key: 'other', label: m.dislike_other },
	];

	const initial = () => feedback;
	let rated = $state(initial());
	let panel = $state<'dislike' | 'sent' | null>(null);
	let reasons = $state<V4DislikeReason[]>([]);
	let note = $state('');
	let includeChat = $state(false);
	let sentWithChat = $state(false);
	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | null = null;
	let regenerating = $state(false);
	let flipUp = $state(false);
	let menuEl = $state<HTMLDivElement>();
	let anchorEl = $state<HTMLDivElement>();
	let cardEl = $state<HTMLElement>();

	async function copyText() {
		try {
			await navigator.clipboard?.writeText(text);
		} catch {
			return;
		}
		copied = true;
		if (copyTimer) clearTimeout(copyTimer);
		copyTimer = setTimeout(() => {
			copied = false;
			copyTimer = null;
		}, 1800);
	}

	async function rate(next: 'liked' | 'disliked') {
		const before = rated;
		const value = rated === next ? null : next;
		rated = value;
		const ok = await onfeedback(value === 'liked' ? 'up' : value === 'disliked' ? 'down' : null);
		if (!ok) {
			rated = before;
			return;
		}
		if (value === 'disliked') {
			reasons = [];
			note = '';
			includeChat = false;
			panel = 'dislike';
			await tick();
			requestAnimationFrame(() => {
				cardEl?.scrollIntoView({ behavior: 'instant', block: 'end' });
			});
		} else {
			panel = null;
		}
	}

	function toggleReason(key: V4DislikeReason) {
		reasons = reasons.includes(key) ? reasons.filter((r) => r !== key) : [...reasons, key];
	}

	async function sendDislike() {
		const payload: V4Dislike = { reasons: [...reasons], note: note.trim(), includeChat };
		if (!(await ondislike(payload))) return;
		sentWithChat = payload.includeChat;
		panel = 'sent';
	}

	async function toggleMenu() {
		regenerating = !regenerating;
		if (!regenerating) return;
		const rect = anchorEl?.getBoundingClientRect();
		let scroller: HTMLElement | null = anchorEl?.parentElement ?? null;
		while (scroller && !/(auto|scroll|hidden)/.test(getComputedStyle(scroller).overflowY)) {
			scroller = scroller.parentElement;
		}
		const containerRect = scroller?.getBoundingClientRect();
		const bottomLimit = containerRect ? Math.min(window.innerHeight, containerRect.bottom) : window.innerHeight - 110;
		const topLimit = containerRect ? Math.max(0, containerRect.top) : 0;
		const estimatedHeight = 164 + (otherModels.length > 0 && onregenerateWith ? Math.min(otherModels.length, 5) * 34 + 34 : 0);
		flipUp = Boolean(rect && bottomLimit - rect.bottom < estimatedHeight + 10 && rect.top - topLimit > bottomLimit - rect.bottom);
		await tick();
		if (rect && menuEl) {
			const actualHeight = menuEl.getBoundingClientRect().height;
			const spaceBelow = bottomLimit - rect.bottom;
			const spaceAbove = rect.top - topLimit;
			flipUp = spaceBelow < actualHeight + 10 && spaceAbove >= spaceBelow;
		}
		menuEl?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
	}

	function pickRegen(style: V4RegenerateStyle) {
		regenerating = false;
		onregenerate?.(style);
	}

	function pickRegenModel(modelKey: string) {
		regenerating = false;
		onregenerateWith?.(modelKey);
	}

	function onMenuKey(event: KeyboardEvent) {
		const items = [...(menuEl?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];
		const at = items.indexOf(document.activeElement as HTMLElement);
		const next = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: items.length - 1 }[event.key];
		if (next !== undefined) {
			event.preventDefault();
			items[(next + items.length) % items.length]?.focus();
		} else if (event.key === 'Escape' || event.key === 'Tab') {
			regenerating = false;
		}
	}

	$effect(() => {
		if (!regenerating) return;
		const away = (event: PointerEvent) => {
			if (anchorEl && !anchorEl.contains(event.target as Node)) regenerating = false;
		};
		document.addEventListener('pointerdown', away, true);
		return () => document.removeEventListener('pointerdown', away, true);
	});
</script>

<div class="crb-root">
	<div role="group" aria-label={m.reply_actions()} class="crb-bar">
		<button
			type="button"
			class="crb-btn"
			aria-label={copied ? m.copy_done() : m.reply_copy()}
			onclick={() => void copyText()}
		>
			<Icon icon={copied ? Check : Copy} size={14} />
		</button>
		<button
			type="button"
			class="crb-btn"
			data-active={rated === 'liked' ? 'accent' : undefined}
			aria-label={m.reply_like()}
			aria-pressed={rated === 'liked'}
			onclick={() => void rate('liked')}
		>
			<Icon icon={ThumbsUp} size={14} />
		</button>
		<button
			type="button"
			class="crb-btn"
			data-active={rated === 'disliked' ? 'neutral' : undefined}
			aria-label={m.reply_dislike()}
			aria-pressed={rated === 'disliked'}
			onclick={() => void rate('disliked')}
		>
			<Icon icon={ThumbsDown} size={14} />
		</button>
		{#if onshare}
			<button type="button" class="crb-btn" aria-label={m.reply_share()} onclick={onshare}>
				<Icon icon={Share2} size={14} />
			</button>
		{/if}
		{#if onregenerate}
			<div bind:this={anchorEl} class="crb-menu-anchor">
				<button
					type="button"
					class="crb-btn"
					aria-label={m.reply_regenerate()}
					aria-haspopup="menu"
					aria-expanded={regenerating}
					onclick={() => void toggleMenu()}
				>
					<Icon icon={RefreshCw} size={14} />
				</button>
				{#if regenerating}
					<div
						bind:this={menuEl}
						role="menu"
						tabindex="-1"
						aria-label={m.reply_regenerate()}
						class="crb-menu"
						data-flip={flipUp ? 'up' : undefined}
						onkeydown={onMenuKey}
					>
						{#each [
							{ style: 'again', label: m.regen_again(), icon: RefreshCw },
							{ style: 'shorter', label: m.regen_shorter(), icon: Minimize2 },
							{ style: 'longer', label: m.regen_longer(), icon: Maximize2 },
							{ style: 'list', label: m.regen_list(), icon: List },
						] as const as item (item.style)}
							<button
								type="button"
								role="menuitem"
								class="crb-menu-item"
								onclick={() => pickRegen(item.style)}
							>
								<Icon icon={item.icon} size={14} />
								<span>{item.label}</span>
							</button>
						{/each}
						{#if otherModels.length > 0 && onregenerateWith}
							<span class="crb-menu-divider" role="separator"></span>
							<p class="crb-menu-head">{m.regen_models()}</p>
							<div class="crb-menu-models">
								{#each otherModels as option (option.key)}
									<button
										type="button"
										role="menuitem"
										class="crb-menu-item"
										onclick={() => pickRegenModel(option.key)}
									>
										<Icon icon={option.source === m.models_nomi_credits() ? Sparkles : Cpu} size={14} />
										<span class="crb-menu-label">{option.label}</span>
										<span class="crb-menu-source">
											{option.source === m.models_nomi_credits() ? option.source : m.regen_source_key()}
										</span>
									</button>
								{/each}
							</div>
						{/if}
					</div>
				{/if}
			</div>
		{/if}
		{#if meta}
			<span class="crb-meta">{meta}</span>
		{/if}
	</div>

	{#if panel === 'dislike'}
		<section bind:this={cardEl} aria-labelledby="{id}-title" class="crb-card">
			<header class="crb-card-head">
				<p id="{id}-title" class="crb-card-title">{m.dislike_title()}</p>
				<button type="button" class="crb-btn" aria-label={m.action_close()} onclick={() => (panel = null)}>
					<Icon icon={X} size={14} />
				</button>
			</header>
			<div class="crb-chips">
				{#each REASONS as reason (reason.key)}
					{@const on = reasons.includes(reason.key)}
					<button
						type="button"
						class="crb-chip"
						data-on={on ? 'true' : undefined}
						aria-pressed={on}
						onclick={() => toggleReason(reason.key)}
					>
						{#if on}<Icon icon={Check} size={12} />{/if}
						<span>{reason.label()}</span>
					</button>
				{/each}
			</div>
			<textarea
				bind:value={note}
				rows="2"
				aria-label={m.dislike_title()}
				placeholder={m.dislike_note_placeholder()}
				class="crb-note outline-none"
			></textarea>
			<label class="crb-check">
				<input type="checkbox" bind:checked={includeChat} />
				<span class="crb-check-copy">
					<span class="crb-check-title">{m.dislike_include_chat()}</span>
					<span class="crb-check-help">{m.dislike_include_chat_help()}</span>
				</span>
			</label>
			<footer class="crb-card-foot">
				<Button variant="ghost" size="sm" onclick={() => (panel = null)}>{m.action_cancel()}</Button>
				<Button variant="primary" size="sm" disabled={reasons.length === 0 && !note.trim()} onclick={() => void sendDislike()}>
					{m.dislike_send()}
				</Button>
			</footer>
		</section>
	{:else if panel === 'sent'}
		<div role="status" class="crb-sent">
			<Icon icon={Check} size={14} />
			<span>{sentWithChat ? m.feedback_sent_chat() : m.feedback_sent()}</span>
		</div>
	{/if}
</div>

<style>
	.crb-root {
		position: relative;
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 10px;
	}

	.crb-bar {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		gap: 2px;
	}

	.crb-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: var(--nv-r-sm);
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.crb-btn:active {
		transform: scale(0.93);
	}

	@media (hover: hover) and (pointer: fine) {
		.crb-btn:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.crb-btn[data-active='accent'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.crb-btn[data-active='neutral'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.crb-meta {
		margin-inline-start: auto;
		padding-inline-start: 10px;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.crb-menu-anchor {
		position: relative;
	}

	.crb-menu {
		position: absolute;
		top: calc(100% + 6px);
		left: 0;
		z-index: 30;
		min-width: 256px;
		max-width: 310px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 5px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.crb-menu-divider {
		display: block;
		height: 1px;
		margin: 4px 6px;
		background: var(--nv-border);
	}

	.crb-menu-head {
		margin: 2px 0 2px;
		padding: 2px 10px;
		font-family: var(--nv-font-mono);
		font-size: 10px;
		font-weight: 600;
		letter-spacing: 0.05em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.crb-menu-models {
		display: flex;
		flex-direction: column;
		gap: 2px;
		max-height: 180px;
		overflow-y: auto;
	}

	.crb-menu-label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.crb-menu-source {
		font-size: 11px;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.crb-menu[data-flip='up'] {
		top: auto;
		bottom: calc(100% + 6px);
	}

	.crb-menu-item {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		padding: 7px 10px;
		border-radius: var(--nv-r-sm);
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.crb-menu-item:hover {
			background: var(--nv-surface-2);
		}
	}

	.crb-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 10px;
		padding: 12px 14px;
		scroll-margin-bottom: 24px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
	}

	.crb-card-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.crb-card-title {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.crb-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.crb-chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		min-height: 30px;
		padding: 0 11px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.crb-chip[data-on='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.crb-note {
		width: 100%;
		min-height: 68px;
		padding: 8px 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-family: inherit;
		font-size: 13px;
		line-height: 1.45;
		resize: vertical;
	}

	.crb-note:focus {
		border-color: var(--nv-accent);
	}

	.crb-check {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		cursor: pointer;
	}

	.crb-check input {
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		margin-top: 2px;
		accent-color: var(--nv-accent);
	}

	.crb-check-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.crb-check-title {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.crb-check-help {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.crb-card-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
	}

	.crb-sent {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 12.5px;
		color: var(--nv-accent-text);
	}
</style>
