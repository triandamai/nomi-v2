<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { launchDateLabel } from '$lib/waitlist/launch';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const locale = getLocale();
	const date = $derived(launchDateLabel(data.status.launchDate, locale));
	const heading = $derived(
		data.outcome === 'verified'
			? m.waitlist_verify_done_heading()
			: data.outcome === 'invalid'
				? m.waitlist_verify_invalid_heading()
				: m.waitlist_verify_failed_heading(),
	);
	const body = $derived(
		data.outcome === 'verified'
			? m.waitlist_verify_done_body({ date })
			: data.outcome === 'invalid'
				? m.waitlist_verify_invalid_body()
				: m.waitlist_verify_failed_body(),
	);
</script>

<svelte:head>
	<title>{m.waitlist_verify_title()}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<section class="vf-hero" aria-labelledby="vf-title">
	<div class="vf-col">
		<div class="vf-mark">
			<Mascot agent="nomi" size={96} mood={data.outcome === 'verified' ? 'happy' : 'idle'} />
		</div>
		{#if data.outcome === 'verified' && data.email}
			<p class="vf-email">{data.email}</p>
		{/if}
		<h1 id="vf-title" class="vf-h1">{heading}</h1>
		<p class="vf-lead">{body}</p>
		<div class="vf-actions">
			{#if data.outcome === 'verified'}
				<a class="vf-action" data-primary href="/manifesto">{m.waitlist_manifesto_link()}</a>
				<a class="vf-action" href={data.waitlistHome}>{m.waitlist_verify_back()}</a>
			{:else if data.outcome === 'invalid'}
				<a class="vf-action" data-primary href={`${data.waitlistHome}#join`}>{m.waitlist_verify_rejoin()}</a>
			{:else}
				<button type="button" class="vf-action" data-primary onclick={() => location.reload()}>{m.waitlist_verify_retry()}</button>
			{/if}
		</div>
	</div>
</section>

<style>
	.vf-hero {
		width: var(--ps-column);
		margin-inline: auto;
		padding-top: clamp(48px, 10vh, 96px);
		padding-bottom: clamp(80px, 10vw, 128px);
	}

	.vf-col {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
	}

	.vf-mark {
		display: inline-flex;
		margin-bottom: 24px;
		margin-inline-start: -6px;
	}

	.vf-email {
		margin: 0 0 12px;
		padding: 5px 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 13px;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}

	.vf-h1 {
		margin: 0;
		font-size: clamp(32px, 4vw, 44px);
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.035em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.vf-lead {
		max-width: 52ch;
		margin: 16px 0 0;
		color: var(--nv-text-2);
		font-size: clamp(17px, 1.4vw, 19px);
		line-height: 1.55;
		text-wrap: pretty;
	}

	.vf-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		margin-top: 28px;
	}

	.vf-action {
		display: inline-flex;
		align-items: center;
		min-height: 42px;
		padding-inline: 16px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text);
		font: inherit;
		font-size: 14px;
		font-weight: 600;
		text-decoration: none;
		cursor: pointer;
		transition: background-color var(--nv-dur-fast) ease;
	}

	.vf-action:hover {
		background: var(--nv-surface-hover);
	}

	.vf-action[data-primary] {
		border-color: transparent;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.vf-action[data-primary]:hover {
		background: color-mix(in oklab, var(--nv-accent) 88%, var(--nv-text));
	}
</style>
