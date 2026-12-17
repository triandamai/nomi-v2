<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ArrowUp, Globe, MessageSquare, Mic, Paperclip, Plus, Presentation, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import ModelPicker, { type ModelOption, type ModelPickerLabels, type ThinkingLevel } from './ModelPicker.svelte';

	export type ComposerMode = 'auto' | 'web' | 'presentation' | 'chat';

	export type ComposerLabels = {
		placeholder?: string;
		ariaLabel?: string;
		attach?: string;
		attachAria?: string;
		modesAria?: string;
		app?: string;
		deck?: string;
		chat?: string;
		voiceAria?: string;
		buildApp?: string;
		createDeck?: string;
		askNomi?: string;
	};

	type Props = {
		value?: string;
		mode?: ComposerMode;
		streaming?: boolean;
		compact?: boolean;
		disabled?: boolean;
		enterSends?: boolean;
		clearOnSubmit?: boolean;
		showVoice?: boolean;
		voiceState?: 'idle' | 'listening';
		attached?: string[];
		models?: ModelOption[];
		modelsLoading?: boolean;
		selectedModel?: string;
		selectedThinking?: ThinkingLevel;
		labels?: ComposerLabels;
		modelLabels?: ModelPickerLabels;
		textarea?: HTMLTextAreaElement;
		header?: Snippet;
		actions?: Snippet;
		onattach?: () => void;
		onvoice?: () => void;
		oninput?: () => void;
		onkeydown?: (event: KeyboardEvent) => void;
		onManageKeys?: () => void;
		onsubmit?: (payload: { text: string; mode: ComposerMode }) => void;
	};

	let {
		value = $bindable(''),
		mode = $bindable<ComposerMode>('auto'),
		streaming = false,
		compact = false,
		disabled = false,
		enterSends = true,
		clearOnSubmit = true,
		showVoice = true,
		voiceState = 'idle',
		attached = $bindable<string[]>([]),
		models,
		modelsLoading = false,
		selectedModel = $bindable('deepseek-v4'),
		selectedThinking = $bindable<ThinkingLevel>('High'),
		labels = {},
		modelLabels,
		textarea = $bindable<HTMLTextAreaElement | undefined>(),
		header,
		actions,
		onattach,
		onvoice,
		oninput,
		onkeydown: onKeyDownProp,
		onManageKeys,
		onsubmit,
	}: Props = $props();

	const ctaLabel = $derived(
		mode === 'web'
			? (labels.buildApp ?? 'Build app')
			: mode === 'presentation'
				? (labels.createDeck ?? 'Create deck')
				: (labels.askNomi ?? 'Ask Nomi'),
	);

	const cannotSend = $derived(!value.trim() || streaming || disabled);

	function handleSubmit() {
		const clean = value.trim();
		if (!clean || streaming || disabled) return;
		onsubmit?.({ text: clean, mode });
		if (clearOnSubmit) value = '';
	}

	function onkeydown(event: KeyboardEvent) {
		onKeyDownProp?.(event);
		if (event.defaultPrevented) return;
		if (event.key === 'Enter' && !event.shiftKey && (enterSends || event.metaKey || event.ctrlKey)) {
			event.preventDefault();
			handleSubmit();
		}
	}

	function handleAttach() {
		if (onattach) {
			onattach();
			return;
		}
		if (!attached.includes('bca-sep-2026.pdf')) attached = [...attached, 'bca-sep-2026.pdf'];
	}
</script>

<div class="pc-root" data-compact={compact} data-nv-composer data-active={streaming}>
	<div class="pc-inner" data-nv-composer-inner>
		{#if header}
			{@render header()}
		{:else if attached.length > 0}
			<div class="pc-files">
				{#each attached as file (file)}
					<span class="pc-file">
						<Icon icon={Paperclip} size={12} />
						<span>{file}</span>
						<button type="button" aria-label="Remove {file}" onclick={() => (attached = attached.filter((f) => f !== file))}>
							<Icon icon={X} size={12} />
						</button>
					</span>
				{/each}
			</div>
		{/if}

		<textarea
			bind:this={textarea}
			bind:value
			rows={compact ? 2 : 3}
			enterkeyhint="send"
			{oninput}
			{onkeydown}
			placeholder={labels.placeholder ?? 'Ask Nomi anything, attach receipts for Dana, or describe an app to build…'}
			aria-label={labels.ariaLabel ?? 'Prompt'}
			class="pc-input"
		></textarea>

		<div class="pc-foot">
			<div class="pc-modes">
				<button
					type="button"
					class="pc-attach"
					aria-label={labels.attachAria ?? 'Attach file'}
					onclick={handleAttach}
				>
					<Icon icon={Plus} size={14} />
					<span class="pc-attach-label">{labels.attach ?? 'Attach'}</span>
				</button>

				<div class="pc-pills" role="radiogroup" aria-label={labels.modesAria ?? 'Output mode'}>
					<button
						type="button"
						role="radio"
						aria-checked={mode === 'web'}
						class="pc-pill"
						data-active={mode === 'web'}
						onclick={() => (mode = mode === 'web' ? 'auto' : 'web')}
					>
						<Icon icon={Globe} size={12} />
						<span>{labels.app ?? 'App'}</span>
					</button>
					<button
						type="button"
						role="radio"
						aria-checked={mode === 'presentation'}
						class="pc-pill"
						data-active={mode === 'presentation'}
						onclick={() => (mode = mode === 'presentation' ? 'auto' : 'presentation')}
					>
						<Icon icon={Presentation} size={12} />
						<span>{labels.deck ?? 'Deck'}</span>
					</button>
					<button
						type="button"
						role="radio"
						aria-checked={mode === 'chat'}
						class="pc-pill"
						data-active={mode === 'chat'}
						onclick={() => (mode = mode === 'chat' ? 'auto' : 'chat')}
					>
						<Icon icon={MessageSquare} size={12} />
						<span>{labels.chat ?? 'Chat'}</span>
					</button>
				</div>
			</div>

			<div class="pc-bar">
				<ModelPicker
					{models}
					loading={modelsLoading}
					labels={modelLabels}
					bind:selectedModel
					bind:selectedThinking
					{onManageKeys}
				/>
				<div class="pc-actions">
					{#if actions}
						{@render actions()}
					{/if}
					{#if showVoice}
						<button
							type="button"
							class="pc-mic"
							data-listening={voiceState === 'listening' ? 'true' : undefined}
							aria-pressed={voiceState === 'listening'}
							aria-label={labels.voiceAria ?? 'Voice input'}
							onclick={() => onvoice?.()}
						>
							<Icon icon={Mic} size={14} />
						</button>
					{/if}
					<button
						type="button"
						class="pc-send"
						disabled={cannotSend}
						aria-disabled={cannotSend ? 'true' : undefined}
						aria-busy={streaming}
						aria-label={ctaLabel}
						onclick={handleSubmit}
					>
						<span class="pc-send-label">{ctaLabel}</span>
						<Icon icon={ArrowUp} size={14} />
					</button>
				</div>
			</div>
		</div>
	</div>
</div>

<style>
	.pc-root {
		width: 100%;
		container-type: inline-size;
	}

	.pc-inner {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 14px 16px 12px;
	}

	.pc-files {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.pc-file {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 8px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
	}

	.pc-file button {
		display: inline-flex;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.pc-input {
		width: 100%;
		resize: none;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14.5px;
		line-height: 1.5;
		outline: none;
	}

	.pc-input::placeholder {
		color: var(--nv-text-3);
	}

	.pc-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding-top: 10px;
		border-top: 1px solid var(--nv-border);
	}

	.pc-modes {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.pc-attach {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding-inline: 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pc-attach:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.pc-attach:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.pc-pills {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 2px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.pc-pill {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 24px;
		padding-inline: 8px;
		border-radius: var(--nv-r-xs);
		border: 0;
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

	.pc-pill:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.pc-pill:hover {
			color: var(--nv-text);
		}
	}

	.pc-pill[data-active='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.pc-bar {
		display: flex;
		flex: 1;
		min-width: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.pc-actions {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.pc-mic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: var(--nv-r-sm);
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pc-mic:active {
		transform: scale(0.95);
	}

	.pc-mic[data-listening='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	@media (hover: hover) and (pointer: fine) {
		.pc-mic:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.pc-send {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 32px;
		padding-inline: 13px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pc-send:not(:disabled):active {
		transform: scale(0.97);
	}

	.pc-send:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	@media (pointer: coarse) {
		.pc-input {
			font-size: 16px;
		}
	}

	@container (max-width: 620px) {
		.pc-inner {
			padding: 12px 12px 10px;
		}

		.pc-input {
			font-size: 16px;
		}

		.pc-foot {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
		}

		.pc-attach-label,
		.pc-send-label {
			display: none;
		}

		.pc-attach {
			width: 40px;
			height: 40px;
			padding-inline: 0;
			justify-content: center;
			border-radius: var(--nv-r-md);
		}

		.pc-pill {
			height: 34px;
			padding-inline: 10px;
		}

		.pc-mic {
			width: 40px;
			height: 40px;
		}

		.pc-send {
			width: 42px;
			height: 42px;
			padding-inline: 0;
			border-radius: var(--nv-r-md);
		}
	}
</style>
