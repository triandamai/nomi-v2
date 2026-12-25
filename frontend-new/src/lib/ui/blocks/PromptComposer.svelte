<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ArrowUp, Check, Globe, MessageSquare, Mic, Paperclip, Plus, Presentation, Square, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Popover from '../primitives/Popover.svelte';
	import type { BuildMode } from '$lib/adapters/build';
	import BuildModePicker from './BuildModePicker.svelte';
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
		planApp?: string;
		createDeck?: string;
		askNomi?: string;
		stop?: string;
		stopAria?: string;
	};

	type Props = {
		value?: string;
		mode?: ComposerMode;
		plans?: boolean;
		buildMode?: BuildMode;
		streaming?: boolean;
		running?: boolean;
		compact?: boolean;
		disabled?: boolean;
		enterSends?: boolean;
		clearOnSubmit?: boolean;
		showModes?: boolean;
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
		onstop?: () => void;
		onsubmit?: (payload: { text: string; mode: ComposerMode; buildMode?: BuildMode }) => void;
	};

	let {
		value = $bindable(''),
		mode = $bindable<ComposerMode>('auto'),
		plans = false,
		buildMode = $bindable<BuildMode>('build'),
		streaming = false,
		running = false,
		compact = false,
		disabled = false,
		enterSends = true,
		clearOnSubmit = true,
		showModes = true,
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
		onstop,
		onsubmit,
	}: Props = $props();

	let toolsOpen = $state(false);

	const choosesMode = $derived(plans && mode === 'web');
	const ctaLabel = $derived(
		mode === 'web'
			? choosesMode && buildMode === 'plan'
				? (labels.planApp ?? 'Make a plan')
				: (labels.buildApp ?? 'Build app')
			: mode === 'presentation'
				? (labels.createDeck ?? 'Create deck')
				: (labels.askNomi ?? 'Ask Nomi'),
	);

	const activeModeLabel = $derived(
		mode === 'web'
			? (labels.app ?? 'App')
			: mode === 'presentation'
				? (labels.deck ?? 'Deck')
				: mode === 'chat'
					? (labels.chat ?? 'Chat')
					: null,
	);

	const isActive = $derived(streaming || running);
	const showStop = $derived(isActive && Boolean(onstop));
	const cannotSend = $derived(!value.trim() || isActive || disabled);

	function handleSubmit() {
		const clean = value.trim();
		if (!clean || isActive || disabled) return;
		onsubmit?.({ text: clean, mode, ...(choosesMode && { buildMode }) });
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
		toolsOpen = false;
		if (onattach) {
			onattach();
			return;
		}
		if (!attached.includes('bca-sep-2026.pdf')) attached = [...attached, 'bca-sep-2026.pdf'];
	}

	function pickMode(next: Exclude<ComposerMode, 'auto'>) {
		mode = mode === next ? 'auto' : next;
		toolsOpen = false;
	}
</script>

<div class="pc-root" data-compact={compact} data-nv-composer data-active={isActive}>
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
			rows={compact ? 1 : 2}
			enterkeyhint="send"
			{oninput}
			{onkeydown}
			placeholder={labels.placeholder ?? 'Ask Nomi anything…'}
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
					<span>{labels.attach ?? 'Attach'}</span>
				</button>

				{#if showModes}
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
				{/if}
			</div>

			<div class="pc-bar">
				<div class="pc-bar-lead" data-choosing={choosesMode ? '' : undefined}>
					<div class="pc-mobile-tools">
						{#if showModes}
							<Popover bind:open={toolsOpen} align="start" ariaLabel={labels.modesAria ?? 'Attach and mode'}>
								{#snippet trigger()}
									<button
										type="button"
										class="pc-plus-btn"
										aria-label={labels.attachAria ?? 'Attach file or choose mode'}
										aria-expanded={toolsOpen}
										aria-haspopup="dialog"
										onclick={() => (toolsOpen = !toolsOpen)}
									>
										<Icon icon={Plus} size={16} />
									</button>
								{/snippet}
								{#snippet content()}
									<div class="pc-sheet">
										<div class="pc-sheet-group">
											<button type="button" class="pc-sheet-row" onclick={handleAttach}>
												<span class="pc-sheet-ic"><Icon icon={Paperclip} size={16} /></span>
												<span class="pc-sheet-label">{labels.attach ?? 'Attach'}</span>
											</button>
										</div>
										<span class="pc-sheet-head">{labels.modesAria ?? 'Output mode'}</span>
										<div class="pc-sheet-group">
											<button
												type="button"
												class="pc-sheet-row"
												data-active={mode === 'web'}
												onclick={() => pickMode('web')}
											>
												<span class="pc-sheet-ic"><Icon icon={Globe} size={16} /></span>
												<span class="pc-sheet-label">{labels.app ?? 'App'}</span>
												{#if mode === 'web'}
													<span class="pc-sheet-check" aria-hidden="true"><Icon icon={Check} size={15} /></span>
												{/if}
											</button>
											<button
												type="button"
												class="pc-sheet-row"
												data-active={mode === 'presentation'}
												onclick={() => pickMode('presentation')}
											>
												<span class="pc-sheet-ic"><Icon icon={Presentation} size={16} /></span>
												<span class="pc-sheet-label">{labels.deck ?? 'Deck'}</span>
												{#if mode === 'presentation'}
													<span class="pc-sheet-check" aria-hidden="true"><Icon icon={Check} size={15} /></span>
												{/if}
											</button>
											<button
												type="button"
												class="pc-sheet-row"
												data-active={mode === 'chat'}
												onclick={() => pickMode('chat')}
											>
												<span class="pc-sheet-ic"><Icon icon={MessageSquare} size={16} /></span>
												<span class="pc-sheet-label">{labels.chat ?? 'Chat'}</span>
												{#if mode === 'chat'}
													<span class="pc-sheet-check" aria-hidden="true"><Icon icon={Check} size={15} /></span>
												{/if}
											</button>
										</div>
									</div>
								{/snippet}
							</Popover>

							{#if activeModeLabel}
								<button
									type="button"
									class="pc-mode-chip"
									aria-label={`${activeModeLabel}`}
									onclick={() => (mode = 'auto')}
								>
									{#if mode === 'web'}
										<Icon icon={Globe} size={12} />
									{:else if mode === 'presentation'}
										<Icon icon={Presentation} size={12} />
									{:else}
										<Icon icon={MessageSquare} size={12} />
									{/if}
									<span class="pc-mode-chip-text">{activeModeLabel}</span>
									<Icon icon={X} size={12} />
								</button>
							{/if}
						{:else}
							<button
								type="button"
								class="pc-plus-btn"
								aria-label={labels.attachAria ?? 'Attach file'}
								onclick={handleAttach}
							>
								<Icon icon={Plus} size={16} />
							</button>
						{/if}
					</div>

					{#if choosesMode}<BuildModePicker value={buildMode} onchange={(next) => (buildMode = next)} />{/if}
					<ModelPicker
						{models}
						loading={modelsLoading}
						labels={modelLabels}
						bind:selectedModel
						bind:selectedThinking
						{onManageKeys}
					/>
				</div>

				<div class="pc-actions">
					{#if actions && !choosesMode}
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
							<Icon icon={Mic} size={15} />
						</button>
					{/if}
					{#if showStop}
						<button
							type="button"
							class="pc-stop"
							aria-label={labels.stopAria ?? labels.stop ?? 'Stop generating'}
							onclick={() => onstop?.()}
						>
							<Icon icon={Square} size={13} />
							<span class="pc-send-label">{labels.stop ?? 'Stop'}</span>
						</button>
					{:else}
						<button
							type="button"
							class="pc-send"
							disabled={cannotSend}
							aria-disabled={cannotSend ? 'true' : undefined}
							aria-busy={isActive}
							aria-label={ctaLabel}
							onclick={handleSubmit}
						>
							<span class="pc-send-label">{ctaLabel}</span>
							<Icon icon={ArrowUp} size={15} />
						</button>
					{/if}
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

	.pc-root::before {
		inset: 0;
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
		min-height: 56px;
		max-height: 180px;
		field-sizing: content;
		resize: none;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14.5px;
		line-height: 1.5;
		outline: none;
	}

	.pc-root[data-compact='true'] .pc-input {
		min-height: 36px;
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

	.pc-mobile-tools {
		display: none;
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
		font-weight: var(--nv-weight-medium, 500);
	}

	.pc-bar {
		display: flex;
		flex: 1;
		min-width: 0;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
	}

	.pc-bar-lead {
		display: flex;
		flex: 1;
		min-width: 0;
		align-items: center;
		gap: 4px;
	}

	.pc-plus-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		cursor: pointer;
		flex-shrink: 0;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pc-plus-btn:active {
		transform: scale(0.94);
	}

	.pc-mode-chip {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		height: 30px;
		padding-inline: 9px 7px;
		border-radius: var(--nv-r-pill);
		border: 0;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: var(--nv-weight-medium, 500);
		cursor: pointer;
		flex-shrink: 0;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
	}

	.pc-mode-chip-text {
		white-space: nowrap;
	}

	.pc-sheet {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 220px;
		padding: 2px 0;
	}

	.pc-sheet-group {
		display: flex;
		flex-direction: column;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		overflow: hidden;
	}

	.pc-sheet-head {
		padding: 2px 4px 0;
		font-size: 12px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		color: var(--nv-text-3);
	}

	.pc-sheet-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 50px;
		padding: 10px 12px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14.5px;
		font-weight: 500;
		line-height: 1.25;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	.pc-sheet-row + .pc-sheet-row {
		border-top: 1px solid var(--nv-border);
	}

	.pc-sheet-row[data-active='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.pc-sheet-row:active {
		background: var(--nv-surface-2);
	}

	.pc-sheet-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.pc-sheet-row[data-active='true'] .pc-sheet-ic {
		border-color: color-mix(in oklab, var(--nv-accent) 32%, var(--nv-border));
		background: var(--nv-elevated);
		color: var(--nv-accent-text);
	}

	.pc-sheet-label {
		flex: 1;
		min-width: 0;
	}

	.pc-sheet-check {
		display: inline-flex;
		color: var(--nv-accent-text);
		flex-shrink: 0;
	}

	.pc-actions {
		display: flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
	}

	.pc-mic {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: var(--nv-r-pill);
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

	.pc-mic[data-listening='true']::after {
		content: '';
		position: absolute;
		inset: -3px;
		border-radius: inherit;
		border: 1.5px solid var(--nv-accent);
		opacity: 0;
		pointer-events: none;
		animation: pc-mic-pulse 1.4s var(--nv-ease-out) infinite;
	}

	@keyframes pc-mic-pulse {
		0% {
			opacity: 0.55;
			transform: scale(0.92);
		}
		100% {
			opacity: 0;
			transform: scale(1.18);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pc-mic[data-listening='true']::after {
			animation: none;
			opacity: 0.45;
		}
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
		font-weight: var(--nv-weight-medium, 500);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pc-send:not(:disabled):active {
		transform: scale(0.96);
	}

	.pc-send:disabled {
		opacity: 0.42;
		cursor: not-allowed;
	}

	.pc-stop {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 32px;
		padding-inline: 13px;
		border-radius: 9px;
		border: 1px solid color-mix(in oklab, var(--nv-danger) 35%, var(--nv-border));
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pc-stop:active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.pc-stop:hover {
			background: color-mix(in oklab, var(--nv-danger) 22%, transparent);
		}
	}

	@media (max-width: 768px), (pointer: coarse) {
		.pc-input {
			font-size: 16px;
		}
	}

	@container (min-width: 621px) and (max-width: 800px) {
		.pc-bar-lead[data-choosing] :global(.mp-trigger-think),
		.pc-foot:has([data-choosing]) .pc-attach span {
			display: none;
		}
	}

	@container (max-width: 620px) {
		.pc-bar-lead[data-choosing] :global(.mp-wrap) {
			flex-shrink: 0;
		}

		.pc-bar-lead[data-choosing] :global(.mp-trigger-name) {
			position: absolute;
			width: 1px;
			height: 1px;
			clip-path: inset(50%);
		}

		.pc-bar-lead[data-choosing] :global(.mp-trigger) {
			padding-inline: 9px;
		}

		.pc-bar-lead[data-choosing] :global(.mp-trigger-ic:last-child) {
			display: none;
		}

		.pc-inner {
			gap: 8px;
			padding: 12px 12px 8px;
		}

		.pc-input {
			line-height: 1.42;
			min-height: 36px;
			max-height: 132px;
			padding-inline: 4px;
		}

		.pc-foot {
			padding-top: 0;
			border-top: 0;
		}

		.pc-modes {
			display: none;
		}

		.pc-mobile-tools {
			display: inline-flex;
		}

		.pc-bar-lead {
			gap: 6px;
		}

		.pc-send-label {
			display: none;
		}

		.pc-actions {
			gap: 2px;
		}

		.pc-mic {
			width: 34px;
			height: 34px;
		}

		.pc-send,
		.pc-stop {
			width: 34px;
			height: 34px;
			padding-inline: 0;
			border-radius: var(--nv-r-pill);
			margin-inline-start: 2px;
		}
	}

	@container (max-width: 330px) {
		.pc-bar-lead[data-choosing] {
			gap: 2px;
		}

		.pc-mode-chip {
			padding-inline: 7px 6px;
		}

		.pc-mode-chip-text {
			display: none;
		}
	}
</style>
