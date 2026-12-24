<script lang="ts" generics="Name extends PanelName">
	import type { Snippet } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import { loadPanel, type PanelName, type PanelOf } from './load';

	type Props = {
		name: Name;
		load?: (name: Name) => Promise<PanelOf<Name>>;
		children: Snippet<[PanelOf<Name>]>;
	};

	let { name, load = loadPanel, children }: Props = $props();

	let attempt = $state(0);
	const arriving = $derived.by(() => {
		void attempt;
		return load(name);
	});
</script>

{#await arriving}
	<div class="lp-skeleton" aria-busy="true">
		<Skeleton shape="line" width="40%" height="20px" />
		<Skeleton shape="card" height="120px" />
		<Skeleton shape="card" height="200px" />
	</div>
{:then Panel}
	{@render children(Panel)}
{:catch}
	<StateBanner
		kind="error"
		title={m.panel_load_failed()}
		detail={m.panel_load_failed_detail()}
		actionLabel={m.action_retry()}
		onAction={() => (attempt += 1)}
	/>
{/await}

<style>
	.lp-skeleton {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
</style>
