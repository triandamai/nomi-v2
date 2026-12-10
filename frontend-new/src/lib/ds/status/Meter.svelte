<script lang="ts">
	type Props = { label: string; value: number; caption?: string; roomy?: boolean };
	let { label, value, caption, roomy = false }: Props = $props();

	const percent = $derived(Math.round(Math.min(Math.max(value, 0), 1) * 100));
	const id = $props.id();
</script>

<div
	role="meter"
	aria-labelledby="{id}-label"
	aria-valuemin={0}
	aria-valuemax={100}
	aria-valuenow={percent}
	aria-valuetext={caption ? `${percent}% · ${caption}` : `${percent}%`}
	class={['flex w-full flex-col', roomy ? 'gap-2' : 'gap-1.5']}
>
	<div class={['flex justify-between', roomy ? 'items-center' : 'items-start']}>
		<span id="{id}-label" class="text-ui font-medium text-text">{label}</span>
		<span class="text-micro font-medium text-text-3 tabular-nums">{percent}%</span>
	</div>
	<div data-track class="h-1.5 w-full overflow-hidden rounded-full bg-surface-2">
		<div data-fill class="h-full rounded-full bg-accent transition-surface" style="width: {Math.min(Math.max(value, 0), 1) * 100}%"></div>
	</div>
	{#if caption}<span class="text-micro text-text-3 tabular-nums">{caption}</span>{/if}
</div>
