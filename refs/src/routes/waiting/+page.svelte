<script lang="ts">
	import Button from '$lib/ui/primitives/Button.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import Wall from '$refs/components/Wall.svelte';

	let { data } = $props();
</script>

<svelte:head><title>Waiting · Sora references</title></svelte:head>

<SiteShell>
	{#if data.refs.length}
		<div class="page" data-nv-scroll>
			<h1 class="sr-only">Waiting for a check</h1>
			<Wall refs={data.refs} label="Waiting for a check" columns={data.columns} />
		</div>
	{:else}
		<Quiet line="Nothing is waiting." heading><Button href="/" size="sm">See all designs</Button></Quiet>
	{/if}
</SiteShell>

<style>
	.page {
		min-height: 0;
		flex: 1;
		overflow-y: auto;
		padding: 8px 24px 40px;
	}

	@media (max-width: 768px) {
		.page {
			padding: 8px 16px calc(32px + env(safe-area-inset-bottom));
		}
	}
</style>
