<script lang="ts">
	import { Check, Copy } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { detectFallbackLanguage, splitCodeSegments, tokenizeCode } from './codeHighlight';

	type Props = {
		text: string;
		phone?: boolean;
		compact?: boolean;
		fallbackAsCode?: boolean;
	};

	let { text, phone = false, compact = false, fallbackAsCode = false }: Props = $props();

	const segments = $derived(splitCodeSegments(text));
	const hasFence = $derived(segments.some((segment) => segment.kind === 'code'));
	const fallbackLang = $derived(detectFallbackLanguage(text));
	let copiedKey = $state<string | null>(null);

	async function copyCode(key: string, code: string) {
		try {
			await navigator.clipboard.writeText(code);
			copiedKey = key;
			setTimeout(() => {
				if (copiedKey === key) copiedKey = null;
			}, 1600);
		} catch {
			copiedKey = null;
		}
	}
</script>

{#snippet codeCard(key: string, code: string, language?: string, file?: string)}
	{@const lines = tokenizeCode(code, language ?? '')}
	<div class="hr-code-card">
		<div class="hr-code-head">
			<span class="hr-code-title">{file || language || 'code'}</span>
			<button type="button" class="hr-copy" onclick={() => void copyCode(key, code)}>
				<Icon icon={copiedKey === key ? Check : Copy} size={12} />
				<span>{copiedKey === key ? m.copy_done() : m.reply_copy()}</span>
			</button>
		</div>
		<pre class="hr-code-pre"><code>{#each lines as line, lineIndex (lineIndex)}<span class="hr-code-line">{#each line as tok, tokIndex (tokIndex)}<span class="hr-tok" data-kind={tok.kind}>{tok.text}</span>{/each}</span>{/each}</code></pre>
	</div>
{/snippet}

<div class="hr-stack" data-compact={compact ? 'true' : undefined}>
	{#if fallbackAsCode && !hasFence && text.trim()}
		<div class="hr-bubble">
			{@render codeCard('fallback', text.trim(), fallbackLang)}
		</div>
	{:else}
		{#each segments as segment, index (index)}
			{#if segment.kind === 'code'}
				<div class="hr-bubble">
					{@render codeCard(`seg-${index}`, segment.code, segment.language, segment.file)}
				</div>
			{:else}
				<p class="hr-text" data-phone={phone ? 'true' : undefined} data-compact={compact ? 'true' : undefined}>
					{segment.text}
				</p>
			{/if}
		{/each}
	{/if}
</div>

<style>
	.hr-stack {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 12px;
	}

	.hr-stack[data-compact='true'] {
		gap: 8px;
	}

	.hr-bubble {
		width: 100%;
		min-width: 0;
	}

	.hr-code-card {
		overflow: hidden;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.hr-code-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 6px 10px 6px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.hr-code-title {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.hr-copy {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 24px;
		padding: 0 8px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 11.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.hr-copy:hover {
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.hr-code-pre {
		margin: 0;
		padding: 12px 14px;
		overflow-x: auto;
		font-family: var(--nv-font-mono);
		font-size: 12.5px;
		line-height: 1.65;
		color: var(--nv-text);
	}

	.hr-code-line {
		display: block;
		min-height: 1.65em;
	}

	.hr-tok[data-kind='keyword'] {
		color: var(--nv-accent-text);
	}

	.hr-tok[data-kind='string'] {
		color: var(--nv-warn);
	}

	.hr-tok[data-kind='comment'] {
		color: var(--nv-text-3);
	}

	.hr-tok[data-kind='number'] {
		color: var(--nv-info);
	}

	.hr-text {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.6;
		color: var(--nv-text-2);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.hr-text[data-phone='true'] {
		font-size: 16px;
		line-height: 1.55;
		color: var(--nv-text);
	}

	.hr-text[data-compact='true'] {
		font-size: 13px;
		line-height: 1.5;
	}
</style>
