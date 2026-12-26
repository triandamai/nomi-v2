<script lang="ts">
	import { tick } from 'svelte';
	import { afterNavigate, goto, invalidate } from '$app/navigation';
	import { navigating, page } from '$app/state';
	import { Columns3, Shuffle, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import BoardChooser from '$refs/components/BoardChooser.svelte';
	import Dock from '$refs/components/Dock.svelte';
	import EndlessWall from '$refs/components/EndlessWall.svelte';
	import FloatingBar from '$refs/components/FloatingBar.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import { findCategory, GROUPS } from '$refs/categories';
	import { COLUMNS_CHANGED, COLUMNS_COOKIE, nextColumns, writeColumns, type Screen } from '$refs/columns';
	import { chosenCategories, toggleCategory, withoutCategory, withParam } from '$refs/search-query';
	import type { WiderSearch } from '$server/search';
	import type { Snapshot } from './$types';

	let { data } = $props();

	const SCREENS: Screen[] = ['wide', 'phone'];
	const ONE_YEAR = 31_536_000;

	let scroller = $state<HTMLDivElement>();
	let columns = $derived(data.columns);
	let chooser = $state<BoardChooser>();
	let chosenRefs = $state<string[] | null>(null);

	const pick = $derived(
		chosenRefs && {
			has: (id: string) => chosenRefs?.includes(id) ?? false,
			toggle: ({ id }: { id: string }) => (chosenRefs = chosenRefs?.includes(id) ? chosenRefs.filter((other) => other !== id) : [...(chosenRefs ?? []), id]),
		},
	);

	const params = $derived(page.url.searchParams);
	const chosen = $derived(chosenCategories(data.input));
	const isNarrowed = $derived(chosen.length > 0 || Boolean(data.input.text) || data.input.textCards);
	const only = $derived(chosen.length === 1 && !data.input.text ? findCategory(chosen[0].group, chosen[0].key) : undefined);
	const amount = $derived(`${data.total.toLocaleString('en')} ${data.input.textCards ? 'note' : 'design'}${data.total === 1 ? '' : 's'}`);
	const heading = $derived(only?.label ?? (data.input.textCards ? 'Notes without a picture' : isNarrowed ? 'Matching designs' : 'All designs'));

	const withoutPage = (url: URL) => withParam(url.searchParams, 'page', null);
	const isSearching = $derived(navigating.to?.route.id === '/' && navigating.from?.route.id === '/' && withoutPage(navigating.from.url) !== withoutPage(navigating.to.url));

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

	function changeColumns(screen: Screen) {
		columns = { ...columns, [screen]: nextColumns(screen, columns[screen]) };
		document.cookie = `${COLUMNS_COOKIE}=${writeColumns(columns)}; path=/; max-age=${ONE_YEAR}; samesite=lax`;
		invalidate(COLUMNS_CHANGED);
	}

	const newMix = () => goto(withParam(params, 'mix', Math.random().toString(36).slice(2, 8)));
	const widerLink = ({ without }: WiderSearch) => (without === 'text' ? withParam(params, 'q', null) : withoutCategory(params, without));
	const widerName = ({ without }: WiderSearch) => (without === 'text' ? 'the words' : without === 'topics' ? 'the topic' : `the ${GROUPS[without].label.toLowerCase()}`);
</script>

<svelte:head><title>{heading} · Sora references</title></svelte:head>

<SiteShell>
	{#snippet actions()}
		<Button variant="ghost" size="sm" onclick={() => (chosenRefs = chosenRefs ? null : [])}>{chosenRefs ? 'Cancel' : 'Choose'}</Button>
		{#each SCREENS as screen (screen)}
			<span class={screen}>
				<Button variant="ghost" size="sm" ariaLabel="Columns: {columns[screen]}" onclick={() => changeColumns(screen)}><Icon icon={Columns3} />{columns[screen]}</Button>
			</span>
		{/each}
		<Button variant="ghost" size="sm" iconOnly ariaLabel="Shuffle" onclick={newMix}><Icon icon={Shuffle} /></Button>
	{/snippet}

	<div class="stage">
		<div class="page" bind:this={scroller} aria-busy={isSearching} data-nv-scroll>
			<header class:sr-only={!isNarrowed}>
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
					<EndlessWall refs={data.refs} total={data.total} page={data.input.page} label={heading} {columns} {scroller} pick={pick ?? undefined} />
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
		{#if chosenRefs}
			<FloatingBar line={chosenRefs.length ? `${chosenRefs.length} chosen` : 'Choose designs for a moodboard'} raised>
				<Button variant="primary" disabled={!chosenRefs.length} onclick={() => chooser?.open(chosenRefs ?? [])}>Moodboard</Button>
			</FloatingBar>
		{/if}
		<Dock {params} input={data.input} matches={data} />
	</div>
</SiteShell>

<BoardChooser bind:this={chooser} />

<style>
	.phone {
		display: none;
	}

	.stage {
		position: relative;
		display: flex;
		min-height: 0;
		flex: 1;
	}

	.page {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		padding: 8px 24px calc(104px + env(safe-area-inset-bottom));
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
	.about {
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

	.results {
		transition: opacity var(--nv-dur-base) ease;
	}

	.page[aria-busy='true'] .results {
		opacity: 0.5;
	}

	@media (max-width: 640px) {
		.wide {
			display: none;
		}

		.phone {
			display: contents;
		}
	}

	@media (max-width: 768px) {
		.page {
			padding: 8px 16px calc(88px + env(safe-area-inset-bottom));
		}

		.chosen a {
			min-height: 44px;
		}
	}
</style>
