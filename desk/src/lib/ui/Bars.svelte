<script lang="ts">
	// One series, one colour: horizontal bars with the value written beside each.
	let { rows, format = (n: number) => String(n), empty = 'No numbers yet' }: { rows: [string, number][]; format?: (n: number) => string; empty?: string } = $props();
	const max = $derived(Math.max(1, ...rows.map((r) => r[1])));
</script>

{#if rows.length}
	<ul class="flex flex-col gap-2">
		{#each rows as [label, v] (label)}
			<li class="grid grid-cols-[96px_minmax(0,1fr)_56px] items-center gap-3 text-caption" title="{label}: {format(v)}">
				<span class="truncate text-text-2">{label}</span>
				<span class="h-2.5"><span class="block h-2.5 rounded-r-xs bg-accent" style:width="{Math.max(2, (v / max) * 100)}%"></span></span>
				<span class="text-right font-mono text-text">{format(v)}</span>
			</li>
		{/each}
	</ul>
{:else}
	<p class="text-caption text-text-3">{empty}</p>
{/if}
