<script lang="ts">
	import { ArrowUpRight, Check, ChevronDown, Cpu } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type ModelOption = {
		id: string;
		label: string;
		provider: string;
		badge: string;
		note: string;
		group: 'nomi' | 'byok';
	};

	export type ThinkingLevel = 'Low' | 'Medium' | 'High';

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
		onSelectModel,
		onSelectThinking,
		onManageKeys,
	}: Props = $props();

	let open = $state(false);
	let wrapEl = $state<HTMLDivElement>();

	const nomiModels = $derived(models.filter((m) => m.group === 'nomi'));
	const byokModels = $derived(models.filter((m) => m.group === 'byok'));
	const currentLabel = $derived(models.find((m) => m.id === selectedModel)?.label ?? models[0]?.label ?? 'Model');

	$effect(() => {
		if (!open || inline) return;
		const onDown = (event: PointerEvent) => {
			if (wrapEl && !wrapEl.contains(event.target as Node)) open = false;
		};
		const onKey = (event: KeyboardEvent) => {
			if (event.key === 'Escape') open = false;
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
			<span>Nomi Credits</span>
			<span class="mp-sec-sub">Included</span>
		</div>
		<div class="mp-list">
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
							<span class="mp-badge">{item.badge}</span>
						</span>
						<span class="mp-row-note">{item.note}</span>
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
				<span>Your API keys</span>
				<button
					type="button"
					class="mp-manage"
					onclick={() => {
						open = false;
						onManageKeys?.();
					}}
				>
					<span>Manage</span>
					<Icon icon={ArrowUpRight} size={12} />
				</button>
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
							<span class="mp-row-note">{item.note}</span>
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
			<span class="mp-think-label">Reasoning</span>
			<span class="mp-think-hint">{THINK_NOTE[selectedThinking]}</span>
		</div>
		<div class="mp-seg" role="radiogroup" aria-label="Reasoning depth">
			{#each LEVELS as level (level)}
				<button
					type="button"
					role="radio"
					aria-checked={selectedThinking === level}
					class="mp-seg-btn"
					data-active={selectedThinking === level}
					onclick={() => chooseThinking(level)}
				>
					{level}
				</button>
			{/each}
		</div>
	</div>
{/snippet}

{#if inline}
	<div class="mp-card" role="menu" aria-label="Choose model and reasoning">
		{@render menuPanel()}
	</div>
{:else}
	<div bind:this={wrapEl} class="mp-wrap">
		<button
			type="button"
			class="mp-trigger"
			aria-expanded={open}
			aria-haspopup="menu"
			onclick={() => (open = !open)}
		>
			<Icon icon={Cpu} size={13} />
			<span class="mp-trigger-name">{currentLabel}</span>
			<span class="mp-trigger-think">{selectedThinking}</span>
			<Icon icon={ChevronDown} size={12} />
		</button>

		{#if open}
			<div class="mp-scrim" role="presentation" onpointerdown={() => (open = false)}></div>
			<div class="mp-pop" data-align={align} role="menu" aria-label="Choose model and reasoning">
				<span class="mp-grabber" aria-hidden="true"></span>
				{@render menuPanel()}
			</div>
		{/if}
	</div>
{/if}

<style>
	.mp-wrap {
		position: relative;
		min-width: 0;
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
		-webkit-tap-highlight-color: transparent;
		transition: background 120ms ease, color 120ms ease;
	}

	@media (hover: hover) {
		.mp-trigger:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.mp-trigger-name {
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
		bottom: calc(100% + 10px);
		inset-inline-start: 0;
		z-index: 40;
		overscroll-behavior: contain;
	}

	.mp-pop[data-align='end'] {
		inset-inline-start: auto;
		inset-inline-end: 0;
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
		font-weight: 600;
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
		transition: background 90ms ease;
	}

	@media (hover: hover) {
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
		font-weight: 600;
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
		font-weight: 600;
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
	}

	.mp-seg-btn[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		font-weight: 600;
		box-shadow: var(--nv-specular);
	}

	.mp-scrim,
	.mp-grabber {
		display: none;
	}

	@media (max-width: 640px) {
		.mp-trigger {
			min-height: 38px;
		}

		.mp-row {
			min-height: 48px;
			padding: 10px 12px;
		}

		.mp-seg-btn {
			min-height: 36px;
		}

		.mp-scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 75;
			background: oklch(0 0 0 / 0.45);
			backdrop-filter: blur(4px);
		}

		.mp-grabber {
			display: block;
			width: 36px;
			height: 4px;
			margin: 8px auto 0;
			border-radius: 999px;
			background: var(--nv-border-strong);
		}

		.mp-pop,
		.mp-pop[data-align='end'] {
			position: fixed;
			top: auto;
			bottom: max(10px, env(safe-area-inset-bottom, 0px));
			inset-inline: 10px;
			z-index: 80;
			width: auto;
			max-height: 78dvh;
			overflow-y: auto;
			border-radius: 20px;
		}
	}
</style>
