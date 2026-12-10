<script lang="ts">
	type Props = { label: string; count?: number | string };
	let { label, count }: Props = $props();
</script>

<h2 class="m-0 flex items-center gap-2 pb-2 text-caption font-medium">
	<span class="text-text-2">{label}</span>
	{#if count !== undefined}<span class="text-micro text-text-3 tabular-nums">{count}</span>{/if}
</h2>
