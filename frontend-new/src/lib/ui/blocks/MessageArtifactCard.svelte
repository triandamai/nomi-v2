<script lang="ts">
	import { ArrowUpRight, Check, Copy } from '@lucide/svelte';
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
		href?: string;
		openLabel?: string;
		countdownSeconds?: number | null;
		stayLabel?: string;
		onCopy?: (code: string) => void;
		onOpen?: () => void;
		onStay?: () => void;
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
		href,
		openLabel = 'Open workspace',
		countdownSeconds = null,
		stayLabel = 'Stay here',
		onCopy,
		onOpen,
		onStay,
	}: Props = $props();

	let tab = $state<'preview' | 'code'>('preview');
	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	function triggerCopy() {
		copied = true;
		onCopy?.(code);
		clearTimeout(copyTimer);
		copyTimer = setTimeout(() => {
			copied = false;
		}, 1600);
	}
</script>

{#if kind === 'project'}
	<article class="ma-launch" aria-label={title}>
		<div class="ma-launch-left">
			<Mascot agent="koda" size={20} live />
			<div class="ma-launch-copy">
				<span class="ma-launch-name">{title}</span>
				<span class="ma-launch-meta">
					{#if status && url}
						{status} · {url}
					{:else if status || url}
						{status || url}
					{/if}
					{#if countdownSeconds !== null && countdownSeconds > 0}
						{#if status || url} · {/if}<span role="status">opening in {countdownSeconds}s</span>
					{/if}
				</span>
			</div>
		</div>
		<div class="ma-launch-actions">
			{#if countdownSeconds !== null && countdownSeconds > 0 && onStay}
				<button type="button" class="ma-stay-btn" onclick={() => onStay?.()}>
					{stayLabel}
				</button>
			{/if}
			{#if href}
				<a class="ma-launch-btn" {href}>
					<span>{openLabel}</span>
					<Icon icon={ArrowUpRight} size={13} />
				</a>
			{:else}
				<button type="button" class="ma-launch-btn" onclick={() => onOpen?.()}>
					<span>{openLabel}</span>
					<Icon icon={ArrowUpRight} size={13} />
				</button>
			{/if}
		</div>
	</article>
{:else}
	<div class="ma-card">
		<div class="ma-head">
			<span class="ma-title">{title}</span>
			<div class="ma-tabs">
				<button type="button" data-active={tab === 'preview'} onclick={() => (tab = 'preview')}>Preview</button>
				<button type="button" data-active={tab === 'code'} onclick={() => (tab = 'code')}>Code</button>
				<button type="button" aria-label={copied ? 'Copied' : 'Copy code'} onclick={triggerCopy}>
					<Icon icon={copied ? Check : Copy} size={12} />
					<span>Copy</span>
				</button>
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
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ma-tabs {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.ma-tabs button {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 28px;
		padding: 0 9px;
		border-radius: 7px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ma-tabs button:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.ma-tabs button:hover {
			color: var(--nv-text);
		}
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
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.ma-banner h3 {
		margin: 0;
		font-size: 17px;
		font-weight: var(--nv-weight-medium, 500);
		letter-spacing: -0.02em;
		text-wrap: balance;
	}

	.ma-banner p {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ma-cta {
		height: 34px;
		margin-top: 4px;
		padding: 0 14px;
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
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ma-cta:active {
		transform: scale(0.97);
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
		touch-action: pan-x pan-y;
	}

	.ma-launch {
		container-type: inline-size;
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ma-launch-left {
		display: flex;
		min-width: 0;
		flex: 1;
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
		font-weight: var(--nv-weight-medium, 500);
		overflow-wrap: anywhere;
	}

	.ma-launch-meta {
		font-size: 12px;
		color: var(--nv-text-3);
		overflow-wrap: anywhere;
	}

	.ma-launch-actions {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}

	.ma-stay-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 32px;
		padding: 0 12px;
		border-radius: 9px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ma-stay-btn:active {
		transform: scale(0.97);
	}

	.ma-launch-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 32px;
		padding: 0 12px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: var(--nv-weight-medium, 500);
		text-decoration: none;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ma-launch-btn:active {
		transform: scale(0.97);
	}

	@container (max-width: 440px) {
		.ma-cta {
			width: 100%;
			min-height: 44px;
			font-size: 13.5px;
			border-radius: var(--nv-r-md);
		}

		.ma-launch {
			flex-direction: column;
			align-items: stretch;
		}

		.ma-launch-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			width: 100%;
		}

		.ma-stay-btn,
		.ma-launch-btn {
			width: 100%;
			min-height: 44px;
			font-size: 13.5px;
			border-radius: var(--nv-r-md);
		}
	}
</style>
