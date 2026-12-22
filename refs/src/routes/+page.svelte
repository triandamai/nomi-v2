<script lang="ts">
	import { tick } from 'svelte';
	import { afterNavigate, goto } from '$app/navigation';
	import { navigating, page } from '$app/state';
	import { Search, Shuffle, SlidersHorizontal, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import TopBar from '$lib/ui/shells/TopBar.svelte';
	import Filters from '$refs/components/Filters.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import Wall from '$refs/components/Wall.svelte';
	import { findCategory, GROUPS } from '$refs/categories';
	import { chosenCategories, toggleCategory, withoutCategory, withParam } from '$refs/search-query';
	import type { WiderSearch } from '$server/search';
	import type { Snapshot } from './$types';

	let { data } = $props();

	let scroller = $state<HTMLDivElement>();
	let filtersOpen = $state(false);
	let words = $derived(data.input.text ?? '');

	const params = $derived(page.url.searchParams);
	const chosen = $derived(chosenCategories(data.input));
	const only = $derived(chosen.length === 1 && !data.input.text ? findCategory(chosen[0].group, chosen[0].key) : undefined);
	const amount = $derived(`${data.total.toLocaleString('en')} ${data.input.textCards ? 'note' : 'design'}${data.total === 1 ? '' : 's'}`);
	const heading = $derived(only?.label ?? (data.input.textCards ? 'Notes without a picture' : chosen.length || data.input.text ? 'Matching designs' : 'All designs'));
	const isSearching = $derived(navigating.to?.route.id === '/');

	const withoutPage = (url: URL) => withParam(url.searchParams, 'page', null);
	afterNavigate(({ from, to, type }) => {
		if (type !== 'popstate' && from?.route.id === '/' && to && withoutPage(from.url) !== withoutPage(to.url)) scroller?.scrollTo({ top: 0 });
	});

	export const snapshot: Snapshot<number> = {
		capture: () => scroller?.scrollTop ?? 0,
		restore: async (top) => {
			await tick();
			scroller?.scrollTo({ top });
		},
	};

	function search(event: SubmitEvent) {
		event.preventDefault();
		goto(withParam(params, 'q', words.trim()), { keepFocus: true });
	}

	const newMix = () => goto(withParam(params, 'mix', Math.random().toString(36).slice(2, 8)));
	const widerLink = ({ without }: WiderSearch) => (without === 'text' ? withParam(params, 'q', null) : withoutCategory(params, without));
	const widerName = ({ without }: WiderSearch) => (without === 'text' ? 'the words' : without === 'topics' ? 'the topic' : `the ${GROUPS[without].label.toLowerCase()}`);
</script>

<svelte:head><title>{heading} · Sora references</title></svelte:head>

{#snippet rail()}
	<div class="rail" data-nv-scroll>
		<Filters {params} input={data.input} counts={data.counts} />
	</div>
{/snippet}

<SiteShell {rail}>
	{#snippet topbar(menu)}
		<TopBar surface="transparent">
			{#snippet leading()}
				<form class="search" role="search" onsubmit={search}>
					<Input type="search" name="q" size="sm" placeholder="Search designs" enterkeyhint="go" maxlength={100} bind:value={words} id="search" />
					<label for="search" class="sr-only">Search designs</label>
					<Button type="submit" variant="ghost" size="sm" iconOnly ariaLabel="Search"><Icon icon={Search} /></Button>
				</form>
			{/snippet}
			{#snippet trailing()}
				<span class="phone-only">
					<Button variant="ghost" size="sm" iconOnly ariaLabel="Filters" onclick={() => (filtersOpen = true)}><Icon icon={SlidersHorizontal} size={18} /></Button>
				</span>
				<Button variant="ghost" size="sm" iconOnly ariaLabel="Shuffle" onclick={newMix}><Icon icon={Shuffle} /></Button>
				{@render menu()}
			{/snippet}
		</TopBar>
	{/snippet}

	<div class="page" bind:this={scroller} aria-busy={isSearching} data-nv-scroll>
		<header>
			<div class="heading">
				<h1>{heading}</h1>
				<p class="amount" role="status">{isSearching ? 'Searching…' : amount}</p>
			</div>
			{#if only?.about}<p class="about">{only.about}</p>{/if}
			{#if chosen.length || data.input.text}
				<ul class="chosen" aria-label="Chosen filters">
					{#if data.input.text}
						<li><a href={withParam(params, 'q', null)} aria-label="Remove the words {data.input.text}">“{data.input.text}”<Icon icon={X} size={14} /></a></li>
					{/if}
					{#each chosen as { group, key, label } (`${group}-${key}`)}
						<li><a href={toggleCategory(params, group, key)} aria-label="Remove {label}">{label}<Icon icon={X} size={14} /></a></li>
					{/each}
				</ul>
			{/if}
		</header>

		{#if data.refs.length}
			<div class="results">
				<Wall refs={data.refs} label={heading} />
				{#if data.refs.length < data.total}
					<div class="more">
						<p>{data.refs.length.toLocaleString('en')} of {amount}</p>
						<Button href={withParam(params, 'page', String(data.input.page + 1))} loading={isSearching}>Load more</Button>
					</div>
				{/if}
			</div>
		{:else}
			<Quiet line={data.wider.length ? 'No design fits all of this. Try it with less:' : 'No design fits this yet.'}>
				{#each data.wider as wider (wider.without)}
					<Button href={widerLink(wider)} size="sm">Without {widerName(wider)} · {wider.total}</Button>
				{:else}
					<Button href="/" size="sm">See all designs</Button>
				{/each}
			</Quiet>
		{/if}
	</div>
</SiteShell>

<Dialog bind:open={filtersOpen} title="Filters">
	<Filters {params} input={data.input} counts={data.counts} />
	{#snippet footer()}
		<Button variant="primary" width="full" onclick={() => (filtersOpen = false)}>Show {amount}</Button>
	{/snippet}
</Dialog>

<style>
	.rail {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		padding-inline: 8px 4px;
	}

	.search {
		display: flex;
		width: min(420px, 100%);
		align-items: center;
		gap: 4px;
	}

	.search > :global(:first-child) {
		flex: 1;
	}

	.phone-only {
		display: none;
	}

	.page {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		padding: 8px 24px 32px;
	}

	header {
		padding-bottom: 20px;
	}

	.heading {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 4px 12px;
	}

	h1 {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
	}

	.amount,
	.about,
	.more p {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
		font-variant-numeric: tabular-nums;
	}

	.about {
		max-width: 60ch;
		margin-top: 4px;
		text-wrap: pretty;
	}

	.chosen {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin: 12px 0 0;
		padding: 0;
		list-style: none;
	}

	.chosen a {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		gap: 6px;
		padding: 0 10px 0 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: var(--nv-text-control);
		text-decoration: none;
	}

	.chosen a:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.results {
		transition: opacity var(--nv-dur-base) ease;
	}

	.page[aria-busy='true'] .results {
		opacity: 0.5;
	}

	.more {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		padding-top: 32px;
	}

	@media (max-width: 768px) {
		.phone-only {
			display: block;
		}

		.page {
			padding: 8px 16px calc(24px + env(safe-area-inset-bottom));
		}

		.chosen a {
			min-height: 44px;
		}
	}
</style>
