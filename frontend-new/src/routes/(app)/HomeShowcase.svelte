<script lang="ts">
	import { Search, X } from '@lucide/svelte';
	import { track } from '$lib/analytics/track';
	import type { ShowcaseApp } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { appTemplates, type AppTemplate } from '$lib/home/templates';
	import { m } from '$lib/paraglide/messages';
	import { hostOf } from '$lib/projects/list';
	import CommunityCard from '$lib/ui/blocks/CommunityCard.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import type { MemberStore } from './memberStore.svelte';

	type Props = { store: MemberStore; onpick: (template: AppTemplate) => void };
	let { store, onpick }: Props = $props();

	type Tab = 'templates' | 'community';
	const AT_FIRST = 4;

	const templates = appTemplates();
	const uid = $props.id();
	let tab = $state<Tab>('templates');
	let query = $state('');
	let all = $state(false);
	let searchEl = $state<HTMLInputElement>();

	const words = $derived(query.trim().toLowerCase().split(/\s+/).filter(Boolean));
	const matches = (...fields: (string | null | undefined)[]) => {
		const text = fields.filter(Boolean).join(' ').toLowerCase();
		return words.every((word) => text.includes(word));
	};
	const foundTemplates = $derived(templates.filter((one) => matches(one.label, one.kind, one.prompt)));
	const foundApps = $derived(store.showcase.filter((one) => matches(one.name, one.blurb, one.team, one.category)));
	const found = $derived(tab === 'templates' ? foundTemplates.length : foundApps.length);
	const shown = $derived(all || words.length > 0 ? Infinity : AT_FIRST);
	const loading = $derived(tab === 'community' && store.streamLoading && store.showcase.length === 0 && !store.showcaseFailed);
	const failed = $derived(tab === 'community' && store.showcaseFailed);
	const nobody = $derived(tab === 'community' && store.showcase.length === 0);

	const tabs = $derived<{ id: Tab; label: string }[]>([
		{ id: 'templates', label: m.home_showcase_templates() },
		{ id: 'community', label: m.home_showcase_community() },
	]);

	function open(next: Tab) {
		if (tab === next) return;
		tab = next;
		all = false;
		track('home.community_click', { stack: next, action: 'filter' });
	}

	function onTabKey(event: KeyboardEvent) {
		if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
		event.preventDefault();
		const at = tabs.findIndex((one) => one.id === tab);
		const to = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1 : (at + (event.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length;
		open(tabs[to].id);
		document.getElementById(`${uid}-${tabs[to].id}`)?.focus();
	}

	function clear() {
		query = '';
		searchEl?.focus();
	}

	function pick(template: AppTemplate) {
		track('home.starter_click', { starter_key: `template_${template.key}`, agent: 'koda', mode: 'app' });
		onpick(template);
	}

	function remix(app: ShowcaseApp) {
		track('home.community_click', { stack: app.stack, action: 'remix' });
		void store.remixShowcase(app.id);
	}
</script>

<section class="hs" aria-labelledby="{uid}-heading">
	<h2 id="{uid}-heading" class="sr-only">{m.home_showcase_heading()}</h2>
	<div class="hs-layout">
		<div class="hs-bar">
			<label class="hs-search" data-nv-search-field>
				<Icon icon={Search} size={16} />
				<input
					bind:this={searchEl}
					bind:value={query}
					type="search"
					aria-label={m.home_showcase_search()}
					placeholder={m.home_showcase_search_short()}
					autocomplete="off"
				/>
				{#if query}
					<button type="button" class="hs-clear" aria-label={m.home_showcase_clear()} onclick={clear}>
						<Icon icon={X} size={14} />
					</button>
				{/if}
			</label>
			<div class="hs-tabs" role="tablist" tabindex="-1" aria-label={m.home_showcase_heading()} onkeydown={onTabKey}>
				{#each tabs as one (one.id)}
					<button
						type="button"
						role="tab"
						id="{uid}-{one.id}"
						class="hs-tab"
						aria-selected={tab === one.id}
						aria-controls="{uid}-panel"
						tabindex={tab === one.id ? 0 : -1}
						onclick={() => open(one.id)}
					>
						{one.label}
					</button>
				{/each}
			</div>
		</div>
		{#if words.length === 0 && found > AT_FIRST}
			<div class="hs-more">
				<Button variant="ghost" onclick={() => (all = !all)}>{all ? m.home_showcase_less() : m.home_showcase_browse_all()}</Button>
			</div>
		{/if}

		<div class="hs-main">
			{#if store.remixError}
				<StateBanner
					kind="error"
					title={m.home_remix_failed()}
					detail={store.remixError}
					actionLabel={m.toast_dismiss()}
					onAction={() => (store.remixError = null)}
				/>
			{/if}

			<div id="{uid}-panel" role="tabpanel" aria-labelledby="{uid}-{tab}">
				{#if loading}
					<div class="hs-grid" role="status" aria-busy="true" aria-label={m.app_loading()}>
						{#each [0, 1, 2, 3] as idx (idx)}
							<div class="hs-wait"><Skeleton shape="card" height="100%" /></div>
						{/each}
					</div>
				{:else if failed}
					<StateBanner
						kind="error"
						title={m.home_community_error_title()}
						detail={m.home_community_error_body()}
						actionLabel={m.home_retry()}
						onAction={() => void store.retryHomeData()}
					/>
				{:else if nobody}
					<StateBanner kind="empty" title={m.home_community_empty_title()} detail={m.home_community_empty_body()} />
				{:else if found === 0}
					<StateBanner
						kind="empty"
						title={m.home_showcase_none_title({ query: query.trim() })}
						detail={m.home_showcase_none_body()}
					/>
				{:else if tab === 'templates'}
					<div class="hs-grid">
						{#each foundTemplates.slice(0, shown) as template (template.key)}
							<CommunityCard
								name={template.label}
								author="Nomi"
								category={template.kind}
								thumbnail={template.picture}
								actionLabel={m.home_template_use_label({ name: template.label })}
								onclick={() => pick(template)}
							/>
						{/each}
					</div>
				{:else}
					<div class="hs-grid">
						{#each foundApps.slice(0, shown) as app (app.id)}
							{@const copyable = app.remixable !== false}
							<CommunityCard
								name={app.name}
								author={app.team || m.home_community_maker_fallback()}
								category={copyable ? m.home_showcase_remix() : m.home_showcase_visit()}
								thumbnail={app.thumbnail}
								blurb={app.blurb}
								host={hostOf(app.url)}
								href={copyable ? undefined : app.url}
								busy={store.remixingId === app.id}
								actionLabel={copyable ? m.home_community_remix_label({ name: app.name }) : m.home_showcase_visit_label({ name: app.name })}
								onclick={copyable ? () => remix(app) : () => track('home.community_click', { stack: app.stack, action: 'visit' })}
							/>
						{/each}
					</div>
				{/if}
			</div>
		</div>
	</div>
</section>

<style>
	.hs {
		position: relative;
		z-index: 1;
		display: flex;
		width: calc(100% - 48px);
		max-width: 1200px;
		box-sizing: border-box;
		flex-shrink: 0;
		flex-direction: column;
		margin: 0 auto 24px;
		padding: 24px;
		border: 1px solid var(--nv-border);
		border-radius: 24px;
		background: var(--nv-surface);
		container-type: inline-size;
	}

	.hs-layout {
		display: grid;
		grid-template-areas: 'bar more' 'main main';
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: 24px 12px;
	}

	.hs-main {
		display: flex;
		min-width: 0;
		grid-area: main;
		flex-direction: column;
		gap: 16px;
	}

	.hs-bar {
		display: flex;
		min-width: 0;
		grid-area: bar;
		justify-self: start;
		align-items: center;
		gap: 4px;
		padding: 4px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-bg);
	}

	.hs-search {
		display: flex;
		width: 128px;
		height: 32px;
		box-sizing: border-box;
		align-items: center;
		gap: 8px;
		padding-inline: 12px 4px;
		border-radius: var(--nv-r-pill);
		color: var(--nv-text-3);
		cursor: text;
		transition: width var(--nv-dur-base) var(--nv-ease-out);
	}

	.hs-search:focus-within,
	.hs-search:has(input:not(:placeholder-shown)) {
		width: 224px;
	}

	.hs-search input {
		width: 100%;
		min-width: 0;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-control);
		appearance: none;
	}

	.hs-search input::placeholder {
		color: var(--nv-text-3);
		opacity: 1;
	}

	.hs-search input::-webkit-search-cancel-button {
		display: none;
	}

	.hs-clear {
		display: inline-flex;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-pill);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.hs-tabs {
		display: flex;
		gap: 4px;
	}

	.hs-tab {
		height: 32px;
		padding-inline: 16px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-pill);
		background: transparent;
		color: var(--nv-text-2);
		font-family: inherit;
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium);
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.hs-tab[aria-selected='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	@media (hover: hover) {
		.hs-tab:hover,
		.hs-clear:hover {
			color: var(--nv-text);
		}
	}

	.hs-more {
		grid-area: more;
	}

	.hs-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 24px;
	}

	.hs-wait {
		aspect-ratio: 16 / 10;
	}

	@container (max-width: 640px) {
		.hs-layout {
			grid-template-areas: 'bar' 'main' 'more';
			grid-template-columns: minmax(0, 1fr);
			gap: 16px;
		}

		.hs-bar {
			justify-self: stretch;
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
			padding: 0;
			border: 0;
			border-radius: 0;
			background: transparent;
		}

		.hs-search,
		.hs-search:focus-within,
		.hs-search:has(input:not(:placeholder-shown)) {
			width: 100%;
			height: 44px;
			padding-inline: 16px 4px;
			border: 1px solid var(--nv-border);
			background: var(--nv-bg);
		}

		.hs-search input {
			font-size: 16px;
		}

		.hs-clear {
			width: 40px;
			height: 40px;
		}

		.hs-tabs {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			padding: 4px;
			border: 1px solid var(--nv-border);
			border-radius: var(--nv-r-pill);
			background: var(--nv-bg);
		}

		.hs-tab {
			height: 44px;
			padding-inline: 8px;
		}

		.hs-more > :global(*) {
			width: 100%;
			min-height: 44px;
			border: 1px solid var(--nv-border-strong);
		}

		.hs-grid {
			gap: 16px;
		}
	}

	@container (max-width: 440px) {
		.hs-grid {
			grid-template-columns: minmax(0, 1fr);
			gap: 24px;
		}
	}

	@media (max-width: 768px) {
		.hs {
			width: calc(100% - 32px);
			margin-bottom: 16px;
			padding: 16px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.hs-search {
			transition: none;
		}
	}
</style>
