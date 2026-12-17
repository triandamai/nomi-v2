<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { daysUntil, launchDateLabel } from '$lib/waitlist/launch';

	let { date, now }: { date: string; now: number } = $props();

	const label = $derived(launchDateLabel(date, getLocale()));
	const days = $derived(daysUntil(date, new Date(now)));
	const countdown = $derived(days > 1 ? m.public_launch_days({ days: days.toLocaleString(getLocale() === 'en' ? 'en-GB' : 'id-ID') }) : days === 1 ? m.public_launch_day_one() : null);
</script>

<p class="lb">
	<span class="lb-dot" aria-hidden="true"></span>
	<span>{m.public_launch({ date: label })}</span>
	{#if countdown}
		<span class="lb-sep" aria-hidden="true">·</span>
		<span class="lb-days">{countdown}</span>
	{/if}
</p>

<style>
	.lb {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 2px 8px;
		max-width: 100%;
		margin: 0;
		padding: 6px 14px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-surface) 80%, transparent);
		box-shadow: var(--nv-specular);
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		line-height: 1.35;
		backdrop-filter: blur(8px);
	}

	.lb-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.lb-sep {
		color: var(--nv-text-3);
	}

	.lb-days {
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}
</style>
