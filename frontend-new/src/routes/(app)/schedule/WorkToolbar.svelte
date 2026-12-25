<script lang="ts">
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { VIEWS, monthName, rangeLabel, type ScheduleView } from '$lib/inbox/schedule';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';

	type Props = { view: ScheduleView; day: string; language: string; zone?: string; compact: boolean; hrefTo: (direction: -1 | 0 | 1) => string; onview: (view: ScheduleView) => void };

	let { view, day, language, zone, compact, hrefTo, onview }: Props = $props();

	const NAME: Record<ScheduleView, () => string> = { day: m.schedule_day, week: m.schedule_week, month: m.schedule_month };
	const options = $derived(VIEWS.filter((one) => !compact || one !== 'day').map((value) => ({ value, label: NAME[value]() })));
	const label = $derived(compact ? monthName(day, language) : rangeLabel(view, day, language));
</script>

<div class="bar" data-compact={compact}>
	<div class="steps">
		<a class="step" href={hrefTo(-1)} aria-label={m.schedule_earlier()} data-sveltekit-noscroll data-sveltekit-keepfocus><Icon icon={ChevronLeft} size={16} /></a>
		<a class="step today" href={hrefTo(0)} data-sveltekit-noscroll data-sveltekit-keepfocus>{m.schedule_today()}</a>
		<a class="step" href={hrefTo(1)} aria-label={m.schedule_later()} data-sveltekit-noscroll data-sveltekit-keepfocus><Icon icon={ChevronRight} size={16} /></a>
	</div>
	<h2 aria-live="polite">{label}</h2>
	{#if zone && !compact}<span class="zone">{m.schedule_zone({ zone: zone.replaceAll('_', ' ') })}</span>{/if}
	<div class="views"><Segmented ariaLabel={m.schedule_label()} {options} value={compact && view === 'day' ? 'week' : view} onchange={(next) => onview(next as ScheduleView)} /></div>
</div>

<style>
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 12px;
	}

	.steps {
		display: flex;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.step {
		display: inline-flex;
		min-width: 34px;
		height: 34px;
		align-items: center;
		justify-content: center;
		color: var(--nv-text-2);
		font-size: 13px;
		text-decoration: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.today {
		padding: 0 12px;
		border-inline: 1px solid var(--nv-border);
		color: var(--nv-text);
	}

	.step:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	h2 {
		margin: 0;
		font-size: 14px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
		font-variant-numeric: tabular-nums;
	}

	.zone {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.views {
		margin-inline-start: auto;
	}

	[data-compact='true'] h2 {
		order: -1;
		flex: 1 0 auto;
	}

	[data-compact='true'] .step {
		min-width: 40px;
		height: 40px;
	}

	[data-compact='true'] .views {
		flex: 1 0 100%;
		margin: 0;
	}

	[data-compact='true'] .views :global(.nv-seg-opt) {
		height: 36px;
	}

	@media (min-width: 600px) {
		[data-compact='true'] h2 {
			flex: 1;
		}

		[data-compact='true'] .views {
			flex: none;
		}

		[data-compact='true'] .views :global(.nv-seg-opt) {
			min-width: 88px;
		}
	}

	@media (hover: hover) and (pointer: fine) {
		.step:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}
</style>
