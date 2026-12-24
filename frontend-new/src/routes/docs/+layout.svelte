<script lang="ts">
	import '$lib/ui/tokens.css';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { bySection, docHref } from '$lib/documentation/docs';
	import Input from '$lib/ui/primitives/Input.svelte';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';

	let { data, children } = $props();

	const locale = $derived({ locale: data.lang });
	const other = $derived(data.lang === 'en' ? 'id' : 'en');
	const slug = $derived(page.params.slug ?? null);
	const sections = $derived(bySection(data.all ?? []));
	const nav = $derived([{ label: m.account_docs({}, locale), href: docHref(null, data.lang), current: !slug }]);
	let query = $derived(page.url.searchParams.get('q') ?? '');
</script>

<div class="dc-root" data-nv-root data-theme={data.theme} lang={data.lang}>
	<PublicShell homeHref={data.signedIn ? '/' : '/welcome'} homeLabel={m.public_home({}, locale)} navLabel={m.public_nav_label({}, locale)} {nav}>
		{#snippet trailing()}<a class="dc-lang" href={docHref(slug, other)} hreflang={other} aria-label={m.public_language({}, locale)}>{other.toUpperCase()}</a>{/snippet}
		<div class="dc-shell">
			<aside class="dc-side" class:dc-away={slug !== null}>
				<form
					role="search"
					action="/docs"
					onsubmit={(event) => {
						event.preventDefault();
						void goto(docHref(null, data.lang, query.trim()), { keepFocus: true });
					}}
				>
					<input type="hidden" name="lang" value={data.lang} />
					<Input type="search" name="q" label={m.docs_search({}, locale)} placeholder={m.docs_search_hint({}, locale)} autocomplete="off" maxlength={200} bind:value={query} />
				</form>
				{#if slug}
					<nav class="dc-nav" aria-label={m.account_docs({}, locale)}>
						{#each sections as section (section.name)}
							{#if section.name}<p>{section.name}</p>{/if}
							{#each section.articles as article (article.slug)}
								<a href={docHref(article.slug, data.lang)} aria-current={article.slug === slug ? 'page' : undefined}>{article.title}</a>
							{/each}
						{/each}
					</nav>
				{/if}
			</aside>
			<div class="dc-main">{@render children()}</div>
		</div>
		{#snippet footer()}
			<p class="dc-foot">{m.docs_stuck({}, locale)} <a href={data.signedIn ? '/settings/help' : '/sign-in?redirect_to=/settings/help'}>{m.docs_ask({}, locale)}</a></p>
		{/snippet}
	</PublicShell>
</div>

<style>
	.dc-root {
		min-height: 100svh;
		font-family: var(--nm-sans);
		-webkit-font-smoothing: antialiased;
	}

	.dc-root :global(.ps-root) {
		--ps-column: min(980px, 100% - 2 * var(--ps-gutter));
	}

	.dc-root :global(.ps-aura) {
		display: none;
	}

	.dc-lang {
		display: inline-flex;
		min-width: 40px;
		min-height: 36px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		color: var(--nv-text-2);
		font-size: 14px;
		font-weight: 500;
		text-decoration: none;
	}

	.dc-lang:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.dc-shell {
		display: flex;
		width: var(--ps-column);
		margin-inline: auto;
		align-items: flex-start;
		gap: 56px;
		padding-block: 40px 80px;
	}

	.dc-shell:not(:has(.dc-nav)) {
		max-width: 640px;
		flex-direction: column;
		align-items: stretch;
		gap: 40px;
	}

	.dc-side {
		display: flex;
		width: 240px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 24px;
	}

	.dc-shell:not(:has(.dc-nav)) .dc-side {
		width: auto;
	}

	.dc-nav {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.dc-nav p {
		margin: 16px 0 4px;
		padding-inline: 10px;
		color: var(--nv-text-3);
		font-size: 12px;
	}

	.dc-nav p:first-child {
		margin-top: 0;
	}

	.dc-nav a {
		padding: 7px 10px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
		font-size: 14px;
		line-height: 1.4;
		text-decoration: none;
	}

	.dc-nav a:hover,
	.dc-nav a[aria-current] {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.dc-main {
		min-width: 0;
		flex: 1;
	}

	.dc-foot {
		margin: 0;
		color: var(--nv-text-2);
		font-size: 14px;
	}

	.dc-foot a {
		color: var(--nv-text);
	}

	@media (max-width: 767px) {
		.dc-shell {
			flex-direction: column;
			align-items: stretch;
			gap: 24px;
			padding-block: 24px 56px;
		}

		.dc-side {
			width: auto;
		}

		.dc-away {
			order: 2;
		}
	}
</style>
