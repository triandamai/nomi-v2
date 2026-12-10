<script lang="ts">
	let { label, count }: { label: string; count?: number | string } = $props();
</script>

<p class="m-0 flex items-center gap-2 text-caption font-medium text-text-3">
	<span>{label}</span>
	{#if count !== undefined}<span class="tabular-nums">{count}</span>{/if}
</p>
