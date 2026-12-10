<script lang="ts">
	import { ArrowUp, Globe, MessageSquare, Mic, Paperclip, Plus, Presentation, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import ModelPicker, { type ThinkingLevel } from './ModelPicker.svelte';

	type ComposerMode = 'auto' | 'web' | 'presentation' | 'chat';

	type Props = {
		value?: string;
		mode?: ComposerMode;
		streaming?: boolean;
		compact?: boolean;
		attached?: string[];
		selectedModel?: string;
		selectedThinking?: ThinkingLevel;
		onsubmit?: (payload: { text: string; mode: ComposerMode }) => void;
	};

	let {
		value = $bindable(''),
		mode = $bindable<ComposerMode>('auto'),
		streaming = false,
		compact = false,
		attached = $bindable<string[]>([]),
		selectedModel = $bindable('deepseek-v4'),
		selectedThinking = $bindable<ThinkingLevel>('High'),
		onsubmit,
	}: Props = $props();

	const ctaLabel = $derived(
		mode === 'web' ? 'Build app' : mode === 'presentation' ? 'Create deck' : 'Ask Nomi',
	);

	function handleSubmit() {
		const clean = value.trim();
		if (!clean) return;
		onsubmit?.({ text: clean, mode });
		value = '';
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			handleSubmit();
		}
	}
</script>

<div class="pc-root" data-compact={compact} data-nv-composer data-active={streaming}>
	<div class="pc-inner" data-nv-composer-inner>
		{#if attached.length > 0}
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
			bind:value
			rows={compact ? 2 : 3}
			{onkeydown}
			placeholder="Ask Nomi anything, attach receipts for Dana, or describe an app to build…"
			aria-label="Prompt"
			class="pc-input"
		></textarea>

		<div class="pc-foot">
			<div class="pc-modes">
				<button
					type="button"
					class="pc-attach"
					aria-label="Attach file"
					onclick={() => {
						if (!attached.includes('bca-sep-2026.pdf')) attached = [...attached, 'bca-sep-2026.pdf'];
					}}
				>
					<Icon icon={Plus} size={14} />
					<span class="pc-attach-label">Attach</span>
				</button>

				<div class="pc-pills" role="radiogroup" aria-label="Output mode">
					<button
						type="button"
						role="radio"
						aria-checked={mode === 'web'}
						class="pc-pill"
						data-active={mode === 'web'}
						onclick={() => (mode = mode === 'web' ? 'auto' : 'web')}
					>
						<Icon icon={Globe} size={12} />
						<span>App</span>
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
						<span>Deck</span>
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
						<span>Chat</span>
					</button>
				</div>
			</div>

			<div class="pc-bar">
				<ModelPicker bind:selectedModel bind:selectedThinking />
				<div class="pc-actions">
					<button type="button" class="pc-mic" aria-label="Voice input">
						<Icon icon={Mic} size={14} />
					</button>
					<button type="button" class="pc-send" disabled={!value.trim()} aria-label={ctaLabel} onclick={handleSubmit}>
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
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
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
		border-radius: 6px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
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
		width: 30px;
		height: 30px;
		border-radius: 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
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
	}

	.pc-send:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	@container (max-width: 560px) {
		.pc-inner {
			padding: 12px 12px 10px;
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
			width: 30px;
			padding-inline: 0;
			justify-content: center;
		}

		.pc-send {
			width: 34px;
			height: 34px;
			padding-inline: 0;
		}
	}
</style>
