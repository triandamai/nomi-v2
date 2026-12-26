<script lang="ts">
	import type { Snippet } from 'svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	let { code, button = 'Copy', children }: { code: string; button?: string; children: Snippet } = $props();

	let outcome = $state<{ code: string; copied: boolean }>();
	const now = $derived(outcome?.code === code ? outcome : undefined);

	async function copy() {
		try {
			await navigator.clipboard.writeText(code);
			outcome = { code, copied: true };
		} catch {
			outcome = { code, copied: false };
		}
	}
</script>

<div class="box">
	{@render children()}
	<pre data-nv-scroll><code>{code}</code></pre>
	<div class="end">
		<Button size="sm" onclick={copy}>{now?.copied ? 'Copied' : button}</Button>
		{#if now?.copied === false}<span role="alert">Couldn’t copy. Select the text above instead.</span>{/if}
	</div>
</div>

<style>
	.box {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 12px;
		margin-bottom: 24px;
		padding: 16px;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		font-size: var(--nv-text-body);
	}

	.box :global(p) {
		margin: 0;
	}

	pre {
		width: 100%;
		margin: 0;
		padding: 12px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		font-size: var(--nv-text-meta);
		line-height: 1.6;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.end {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px;
	}
</style>
