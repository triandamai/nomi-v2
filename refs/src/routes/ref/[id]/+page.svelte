<script lang="ts">
	import { tick } from 'svelte';
	import { enhance } from '$app/forms';
	import { afterNavigate, goto } from '$app/navigation';
	import { ArrowLeft, ExternalLink, LayoutDashboard, Pencil, Trash2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import BoardChooser from '$refs/components/BoardChooser.svelte';
	import Dock from '$refs/components/Dock.svelte';
	import EndlessWall from '$refs/components/EndlessWall.svelte';
	import FloatingBar from '$refs/components/FloatingBar.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import { GROUP_KEYS, GROUPS, labelOf } from '$refs/categories';
	import { readSearch } from '$refs/search-query';
	import type { Snapshot } from './$types';

	let { data } = $props();

	const HALF_THE_SCREEN = '0px 0px -50% 0px';
	const wholeLibrary = new URLSearchParams();

	const ref = $derived(data.ref);
	const isRemoved = $derived(ref.state === 'hidden');
	const isWaiting = $derived(ref.state === 'waiting');
	const sourceHost = $derived(ref.sourceUrl ? new URL(ref.sourceUrl).hostname.replace(/^www\./, '') : '');
	const rows = $derived(GROUP_KEYS.map((group) => ({ group, keys: [ref[group]].flat().filter(Boolean) })).filter(({ keys }) => keys.length));

	let chooser = $state<BoardChooser>();
	let cameFromHere = $state(false);
	let scroller = $state<HTMLDivElement>();
	let isAtSimilar = $state(false);
	afterNavigate(({ from, to, type }) => {
		if (from?.url.pathname === to?.url.pathname) return;
		cameFromHere = Boolean(from);
		if (type !== 'popstate') scroller?.scrollTo({ top: 0 });
	});
	export const snapshot: Snapshot<number> = {
		capture: () => scroller?.scrollTop ?? 0,
		restore: async (top) => {
			await tick();
			scroller?.scrollTo({ top });
		},
	};

	function watchSimilar(similar: HTMLElement) {
		const watcher = new IntersectionObserver((entries) => (isAtSimilar = entries.at(-1)!.isIntersecting), { root: scroller, rootMargin: HALF_THE_SCREEN });
		watcher.observe(similar);
		return () => {
			watcher.disconnect();
			isAtSimilar = false;
		};
	}

	const goBack = () => (cameFromHere ? history.back() : goto('/'));
</script>

<svelte:head><title>{ref.title} · Sora references</title></svelte:head>

<SiteShell>
	<div class="stage">
		{#if isAtSimilar}
			<div class="bars"><Dock params={wholeLibrary} input={readSearch(wholeLibrary)} opens="/" /></div>
		{:else if !isRemoved}
			<div class="bars">
				<FloatingBar>
					{#if ref.state === 'live' && ref.width}
						<Button variant="ghost" onclick={() => chooser?.open([ref.id])}><Icon icon={LayoutDashboard} />Moodboard</Button>
					{/if}
					<Button variant="ghost" href="/ref/{ref.id}/edit"><Icon icon={Pencil} />Edit</Button>
					<form method="POST" action="?/remove" use:enhance>
						<Button type="submit" variant="ghost"><Icon icon={Trash2} />Remove</Button>
					</form>
					{#if isWaiting}
						<form method="POST" action="?/add" use:enhance>
							<Button type="submit" variant="primary">Add to library</Button>
						</form>
					{/if}
				</FloatingBar>
			</div>
		{/if}
		<div class="page" bind:this={scroller} data-nv-scroll>
			<div class="back">
				<Button variant="ghost" size="sm" onclick={goBack}><Icon icon={ArrowLeft} />Back</Button>
			</div>
			{#if isRemoved}
				<Quiet line="“{ref.title}” is removed. Nobody can find it, and neither can Sora." heading>
					<form method="POST" action="?/restore" use:enhance>
						<Button type="submit" size="sm">Bring it back</Button>
					</form>
				</Quiet>
			{:else}
				<article>
					{#if ref.width && ref.height}
						<div class="picture">
							<img src="/picture/{ref.id}/large" width={ref.width} height={ref.height} alt={ref.title} style:background-color={ref.palette[0]} />
						</div>
					{/if}
					<div class="facts">
						<div class="intro">
							{#if isWaiting}<p class="quiet waiting">Waiting for a check{ref.savedBy ? `, saved by ${ref.savedBy}` : ''}. Look at the categories before you add it.</p>{/if}
							<h1>{ref.title}</h1>
							{#if ref.maker}<p class="quiet">{ref.maker}</p>{/if}
							{#if ref.sourceUrl}
								<a class="source" href={ref.sourceUrl} target="_blank" rel="noreferrer noopener">{sourceHost}<Icon icon={ExternalLink} size={14} /></a>
							{:else}
								<p class="quiet">No source link saved</p>
							{/if}
						</div>
						{#if ref.take}
							<div><h2>Take</h2><p>{ref.take}</p></div>
						{/if}
						{#if ref.skip}
							<div><h2>Skip</h2><p>{ref.skip}</p></div>
						{/if}
						{#if ref.note}
							<div><h2>How it is built</h2><p class="note">{ref.note}</p></div>
						{/if}
						<dl>
							{#each rows as { group, keys } (group)}
								<div>
									<dt>{GROUPS[group].label}</dt>
									<dd>
										{#each keys as key (key)}<a href="/?{group}={key}">{labelOf(group, key)}</a>{/each}
									</dd>
								</div>
							{/each}
							{#if ref.palette.length}
								<div>
									<dt>Colours</dt>
									<dd class="colours">
										{#each ref.palette as colour (colour)}<span><i style:background-color={colour}></i>{colour}</span>{/each}
									</dd>
								</div>
							{/if}
						</dl>
						{#if ref.editedBy}<p class="quiet small">Last changed by {ref.editedBy}</p>{/if}
					</div>
				</article>
				{#if data.similar.length}
					<section {@attach watchSimilar}>
						<h2>Similar designs</h2>
						<EndlessWall refs={data.similar} total={data.similarTotal} page={data.page} label="Similar designs" columns={data.columns} {scroller} />
					</section>
				{/if}
			{/if}
		</div>
	</div>
</SiteShell>

<BoardChooser bind:this={chooser} />

<style>
	.stage {
		position: relative;
		display: flex;
		min-height: 0;
		flex: 1;
	}

	.bars {
		position: absolute;
		inset: 0;
		z-index: 10;
		pointer-events: none;
	}

	.page {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		padding: 8px 24px calc(104px + env(safe-area-inset-bottom));
	}

	.back {
		margin-inline-start: -8px;
		padding-bottom: 16px;
	}

	article {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 320px;
		align-items: start;
		gap: 32px;
	}

	.picture {
		display: flex;
		justify-content: center;
	}

	img {
		max-width: 100%;
		height: auto;
		border-radius: var(--nv-r-lg);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.facts {
		position: sticky;
		top: 24px;
		display: flex;
		flex-direction: column;
		gap: 24px;
		font-size: var(--nv-text-body);
		line-height: 20px;
	}

	article:not(:has(.picture)) {
		grid-template-columns: minmax(0, 560px);
	}

	h1,
	h2,
	p,
	dl,
	dd {
		margin: 0;
	}

	h1 {
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
		line-height: 24px;
		text-wrap: balance;
	}

	h2,
	dt {
		margin-bottom: 4px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-regular);
	}

	p {
		text-wrap: pretty;
	}

	.intro {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 4px;
	}

	.note {
		white-space: pre-line;
	}

	.quiet {
		color: var(--nv-text-2);
	}

	.waiting {
		margin-bottom: 12px;
	}

	.small {
		font-size: var(--nv-text-meta);
	}

	dl {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding-top: 24px;
		border-top: 1px solid var(--nv-border);
	}

	dd {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 14px;
	}

	.source,
	dd a {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		border-radius: var(--nv-r-xs);
		color: var(--nv-accent-text);
		text-decoration: none;
	}

	:is(.source, dd a):focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.colours {
		row-gap: 4px;
	}

	.colours span {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-variant-numeric: tabular-nums;
	}

	.colours i {
		width: 16px;
		height: 16px;
		border-radius: var(--nv-r-pill);
		box-shadow: inset 0 0 0 1px var(--nv-img-outline);
	}

	section {
		padding-top: 40px;
	}

	section h2 {
		margin-bottom: 12px;
		color: var(--nv-text);
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
	}

	@media (prefers-reduced-motion: no-preference) {
		.bars {
			transition: opacity var(--nv-dur-base) var(--nv-ease-out);

			@starting-style {
				opacity: 0;
			}
		}
	}

	@media (hover: hover) and (pointer: fine) {
		:is(.source, dd a):hover {
			text-decoration: underline;
			text-underline-offset: 3px;
		}
	}

	@media (max-width: 900px) {
		article {
			grid-template-columns: minmax(0, 1fr);
			gap: 24px;
		}

		.facts {
			position: static;
		}
	}

	@media (max-width: 768px) {
		.page {
			padding: 8px 16px calc(88px + env(safe-area-inset-bottom));
		}

		.source,
		dd a {
			min-height: 44px;
			margin-block: -12px;
		}

		dd {
			gap: 24px 18px;
		}
	}
</style>
