<script lang="ts">
	import { ArrowUpRight } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';

	type Props = {
		kind?: 'preview' | 'project';
		title: string;
		badge?: string;
		headline?: string;
		subline?: string;
		cta?: string;
		code?: string;
		status?: string;
		url?: string;
		onCopy?: (code: string) => void;
		onOpen?: () => void;
	};

	let {
		kind = 'preview',
		title,
		badge = 'Live component',
		headline = 'Bayar cepat pakai QRIS · 0% biaya admin',
		subline = 'Scan langsung dari meja kasir atau konfirmasi otomatis ke struk digital.',
		cta = 'Coba di Preview',
		code = '<section class="qris-banner">...</section>',
		status = 'Live · v3',
		url = 'warung-kopi.nomi.build',
		onCopy,
		onOpen,
	}: Props = $props();

	let tab = $state<'preview' | 'code'>('preview');
</script>

{#if kind === 'project'}
	<div class="ma-launch">
		<div class="ma-launch-left">
			<Mascot agent="koda" size={20} live={false} />
			<div class="ma-launch-copy">
				<span class="ma-launch-name">{title}</span>
				<span class="ma-launch-meta">{status} · {url}</span>
			</div>
		</div>
		<button type="button" class="ma-launch-btn" onclick={() => onOpen?.()}>
			<span>Open workspace</span>
			<Icon icon={ArrowUpRight} size={13} />
		</button>
	</div>
{:else}
	<div class="ma-card">
		<div class="ma-head">
			<span class="ma-title">{title}</span>
			<div class="ma-tabs">
				<button type="button" data-active={tab === 'preview'} onclick={() => (tab = 'preview')}>Preview</button>
				<button type="button" data-active={tab === 'code'} onclick={() => (tab = 'code')}>Code</button>
				<button type="button" onclick={() => onCopy?.(code)}>Copy</button>
				<button type="button" onclick={() => onOpen?.()}>Expand</button>
			</div>
		</div>
		{#if tab === 'preview'}
			<div class="ma-banner" data-nv-aura-backdrop>
				<span class="ma-badge">{badge}</span>
				<h3>{headline}</h3>
				<p>{subline}</p>
				<button type="button" class="ma-cta" onclick={() => onOpen?.()}>{cta}</button>
			</div>
		{:else}
			<pre class="ma-code"><code>{code}</code></pre>
		{/if}
	</div>
{/if}

<style>
	.ma-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		overflow: hidden;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		container-type: inline-size;
	}

	.ma-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 10px 12px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ma-title {
		font-size: 12.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ma-tabs {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.ma-tabs button {
		height: 26px;
		padding: 0 9px;
		border-radius: 7px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.ma-tabs button[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.ma-banner {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		padding: 20px;
	}

	.ma-badge {
		padding: 2px 8px;
		border-radius: 999px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11px;
		font-weight: 600;
	}

	.ma-banner h3 {
		margin: 0;
		font-size: 17px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.ma-banner p {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.ma-cta {
		height: 32px;
		margin-top: 4px;
		padding: 0 13px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
	}

	.ma-code {
		margin: 0;
		padding: 14px;
		overflow-x: auto;
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		line-height: 1.55;
	}

	.ma-launch {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 14px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ma-launch-left {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
	}

	.ma-launch-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.ma-launch-name {
		font-size: 13.5px;
		font-weight: 600;
	}

	.ma-launch-meta {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.ma-launch-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 12px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
	}
</style>
