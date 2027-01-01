<script lang="ts">
	import '$lib/ui/tokens.css';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';
	import StatusScene from './StatusScene.svelte';

	// Nomi's 404 and error pages on Design System v4: the crew acts it out, the status in mono,
	// what happened, and always a Nomi-emerald way back. `inShell` renders a section when wrapped
	// inside PublicShell's own main landmark.
	let {
		status,
		message = '',
		fill = false,
		inShell = false,
	}: { status: number; message?: string; fill?: boolean; inShell?: boolean } = $props();

	const notFound = $derived(status === 404);
	const QUIET = ['Internal Error', 'Not Found', m.error_title()];
	const detail = $derived(!notFound && message && !QUIET.includes(message) ? message : '');
</script>

{#snippet content()}
	<StatusScene variant={notFound ? 'lost' : 'broken'} />
	<p class="sp-code">{status}</p>
	<h1 class="sp-title">{notFound ? m.error_404_title() : m.error_500_title()}</h1>
	<p class="sp-body">{notFound ? m.error_404_text() : m.error_500_text()}</p>
	{#if detail}<p class="sp-detail">{detail}</p>{/if}
	<div class="sp-actions">
		<Button variant="primary" href="/">{m.error_home()}</Button>
		{#if !notFound}<Button variant="secondary" onclick={() => location.reload()}>{m.error_retry()}</Button>{/if}
	</div>
{/snippet}

{#if inShell}
	<section class="sp-wrap sp-shell" data-status-page={status}>
		{@render content()}
	</section>
{:else}
	<main class={['sp-wrap', fill && 'sp-fill']} data-nv-root={fill ? '' : undefined} data-status-page={status}>
		{@render content()}
	</main>
{/if}

<style>
	.sp-wrap {
		display: flex;
		width: 100%;
		min-width: 0;
		min-height: 100%;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		padding: 32px 16px;
		text-align: center;
	}

	.sp-shell {
		flex: 1;
		padding-block: clamp(48px, 10vh, 96px);
	}

	.sp-fill {
		min-height: 100dvh;
		background: var(--nv-bg, var(--nm-bg));
		color: var(--nv-text, var(--nm-text));
	}

	.sp-code {
		margin: 0;
		font-family: var(--nm-mono);
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-accent-text, var(--nm-accent));
		font-variant-numeric: tabular-nums;
	}

	.sp-title {
		margin: 0;
		font-size: clamp(24px, 3vw, 30px);
		line-height: 1.18;
		letter-spacing: -0.025em;
		font-weight: 500;
		color: var(--nv-text, var(--nm-text));
		text-wrap: balance;
	}

	.sp-body {
		margin: 0;
		max-width: 46ch;
		font-size: 15px;
		line-height: 1.55;
		color: var(--nv-text-2, var(--nm-text-2));
		text-wrap: pretty;
	}

	.sp-detail {
		margin: 0;
		max-width: 56ch;
		font-family: var(--nm-mono);
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3, var(--nm-text-3));
		overflow-wrap: anywhere;
	}

	.sp-actions {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 10px;
		padding-top: 8px;
	}
</style>
