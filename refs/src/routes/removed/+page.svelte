<script lang="ts">
	import { enhance } from '$app/forms';
	import Button from '$lib/ui/primitives/Button.svelte';
	import TopBar from '$lib/ui/shells/TopBar.svelte';
	import ListPage from '$refs/components/ListPage.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import { labelOf } from '$refs/categories';

	let { data } = $props();
</script>

<svelte:head><title>Removed · Sora references</title></svelte:head>

<SiteShell>
	{#snippet topbar(menu)}
		<TopBar surface="transparent">{#snippet trailing()}{@render menu()}{/snippet}</TopBar>
	{/snippet}
	{#if data.refs.length}
		<ListPage title="Removed" about="Hidden from the library and from Sora. Bring one back at any time.">
			<ul>
				{#each data.refs as ref (ref.id)}
					<li>
						<div><strong>{ref.title}</strong><span>{labelOf('kind', ref.kind)}</span></div>
						<form method="POST" action="?/restore" use:enhance>
							<input type="hidden" name="id" value={ref.id} />
							<Button type="submit" size="sm" ariaLabel="Bring back {ref.title}">Bring back</Button>
						</form>
					</li>
				{/each}
			</ul>
		</ListPage>
	{:else}
		<Quiet line="Nothing is removed." heading><Button href="/" size="sm">See all designs</Button></Quiet>
	{/if}
</SiteShell>
