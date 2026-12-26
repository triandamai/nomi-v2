<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import type { AdminJourneys, JourneyMoment } from '$lib/admin/api';
	import { full, usd } from '$lib/admin/format';
	import { formatDecimal, waitTime } from '$lib/admin/analytics';
	import Card from '$lib/ui/primitives/Card.svelte';

	type Props = { journeys: AdminJourneys; language: string };
	let { journeys, language }: Props = $props();

	const labels: Record<JourneyMoment, () => string> = {
		first_word: m.admin_journey_first_word,
		opened: m.admin_journey_opened,
		preview_running: m.admin_journey_preview,
		first_page: m.admin_journey_first_page,
		first_version: m.admin_journey_first_version,
		first_link: m.admin_journey_first_link,
	};
	const cost = $derived(journeys.cost_per_first_version_usd);
</script>

<Card padding="none">
	<header>
		<h2>{m.admin_journey_title()}</h2>
		<p>{m.admin_journey_note()}</p>
	</header>
	{#if journeys.projects === 0}
		<p class="empty">{m.admin_journey_empty()}</p>
	{:else}
		<div class="scroll" data-nv-scroll role="region" aria-label={m.admin_journey_title()}>
			<table>
				<thead>
					<tr>
						<th scope="col">{m.admin_journey_col_moment()}</th>
						<th scope="col" class="num">{m.admin_journey_col_time()}</th>
						<th scope="col" class="num">{m.admin_journey_col_reached()}</th>
					</tr>
				</thead>
				<tbody>
					{#each journeys.moments as row (row.moment)}
						<tr>
							<th scope="row">{labels[row.moment]()}</th>
							<td class="num">{waitTime(row.seconds, language)}</td>
							<td class="num">{m.admin_journey_reached({ count: full(row.reached, language), total: full(journeys.projects, language) })}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<dl>
			<div>
				<dt>{m.admin_journey_stops()}</dt>
				<dd>{formatDecimal(journeys.stops, language)}</dd>
			</div>
			<div>
				<dt>{m.admin_journey_cost()}</dt>
				<dd>{cost === null ? '—' : usd(cost, language)}</dd>
			</div>
		</dl>
	{/if}
</Card>

<style>
	header {
		padding: 16px 16px 12px;
	}
	h2 {
		margin: 0;
		color: var(--nv-text);
		font-size: 14px;
		font-weight: 600;
		line-height: 20px;
	}
	p {
		margin: 4px 0 0;
		color: var(--nv-text-muted);
		font-size: 13px;
		line-height: 20px;
	}
	.empty {
		padding: 0 16px 16px;
	}
	.scroll {
		overflow-x: auto;
	}
	table {
		width: 100%;
		border-collapse: collapse;
		color: var(--nv-text);
		font-size: 13px;
		line-height: 20px;
	}
	th,
	td {
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		font-weight: 400;
		text-align: start;
		white-space: nowrap;
	}
	thead th {
		color: var(--nv-text-muted);
		font-size: 12px;
	}
	.num {
		font-variant-numeric: tabular-nums;
		text-align: end;
	}
	dl {
		display: flex;
		flex-wrap: wrap;
		gap: 12px 32px;
		margin: 0;
		padding: 12px 16px 16px;
		border-top: 1px solid var(--nv-border);
	}
	dt {
		color: var(--nv-text-muted);
		font-size: 12px;
		line-height: 16px;
	}
	dd {
		margin: 2px 0 0;
		color: var(--nv-text);
		font-size: 14px;
		font-variant-numeric: tabular-nums;
		font-weight: 600;
		line-height: 20px;
	}
</style>
