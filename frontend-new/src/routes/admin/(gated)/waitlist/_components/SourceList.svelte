<script lang="ts">
	import { ratio } from '$lib/admin/waitlist';

	type Row = { key: string; label: string; signups: number; detail?: string };
	type Props = {
		title: string;
		description: string;
		rows: Row[];
		total: number;
		empty: string;
		number: (value: number) => string;
		percent: (share: number) => string;
	};
	let { title, description, rows, total, empty, number, percent }: Props = $props();

	const most = $derived(Math.max(1, ...rows.map((row) => row.signups)));
</script>

<section class="flex min-w-0 flex-col gap-4 rounded-md bg-bg p-4 outline -outline-offset-1 outline-border">
	<header class="flex flex-col gap-0.5">
		<h3 class="text-ui font-medium text-text">{title}</h3>
		<p class="text-caption text-text-3">{description}</p>
	</header>
	{#if rows.length === 0}
		<p class="text-caption text-text-3">{empty}</p>
	{:else}
		<ol class="flex flex-col gap-3.5">
			{#each rows as row (row.key)}
				<li class="flex min-w-0 flex-col gap-1.5">
					<div class="flex items-baseline justify-between gap-3">
						<span class="min-w-0 truncate text-ui text-text" title={row.label}>{row.label}</span>
						<span class="flex shrink-0 items-baseline gap-3 font-mono text-caption tabular-nums">
							<span class="text-text">{number(row.signups)}</span>
							<span class="w-14 text-end text-text-3">{percent(ratio(row.signups, total))}</span>
						</span>
					</div>
					<div class="h-1.5 overflow-hidden rounded-full bg-surface-2" aria-hidden="true">
						<div class="h-full rounded-full bg-accent" style:width={`${(row.signups / most) * 100}%`}></div>
					</div>
					{#if row.detail}<span class="text-label text-text-3">{row.detail}</span>{/if}
				</li>
			{/each}
		</ol>
	{/if}
</section>
