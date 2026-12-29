<script lang="ts">
	import '$lib/ui/tokens.css';
	import '$lib/ui/scrim.css';
	import { onMount, tick, type Component, type Snippet } from 'svelte';
	import { Bell, Brain, Building2, Cpu, CreditCard, HelpCircle, Lightbulb, LogOut, Plug, Scale, SlidersHorizontal, User, Users, X } from '@lucide/svelte';
	import { afterNavigate, beforeNavigate, goto, preloadData, pushState, replaceState } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import type { WorkspaceRow } from '$lib/adapters/shell';
	import type { Theme } from '$lib/theme';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { ACCOUNT, isSettingsPath, sectionFile, settingsPopup } from '$lib/settings/popup.svelte';

	type Row = { href: string; label: string; icon: typeof User; meta?: string };
	type Props = {
		person: { name: string; avatar?: string | null };
		plan?: string;
		workspaces: WorkspaceRow[];
		workspaceId?: string;
		theme: Theme;
		phone: boolean;
		loading?: boolean;
		onSignOut: () => void;
		section: Snippet;
	};

	let { person, plan, workspaces, workspaceId, theme, phone, loading = false, onSignOut, section }: Props = $props();

	const PAGES = import.meta.glob<{ default: Component<Record<string, unknown>> }>('./settings/**/+page.svelte');
	const FILES = Object.keys(PAGES);

	const direct = $derived(!!page.route.id?.startsWith('/(app)/settings'));
	const shown = $derived(!phone && (direct || settingsPopup.url !== null));
	const url = $derived(settingsPopup.url ?? page.url);

	let opened = $state.raw<{ path: string; view: Component<Record<string, unknown>>; data: Record<string, unknown> } | null>(null);
	let failed = $state(false);
	let panel = $state<HTMLElement>();
	let returnTo: HTMLElement | null = null;
	let asking = $state<{ go: () => void } | null>(null);
	let request = 0;

	async function read(target: URL) {
		const mine = ++request;
		failed = false;
		const file = sectionFile(target.pathname, FILES);
		if (!file) return void (failed = true);
		try {
			const [answer, view] = await Promise.all([preloadData(target.pathname + target.search), PAGES[file]()]);
			if (mine !== request) return;
			if (answer.type === 'redirect') {
				const next = new URL(answer.location, target);
				return next.origin === target.origin && isSettingsPath(next.pathname) ? open(next) : void location.assign(answer.location);
			}
			if (answer.status !== 200) return void (failed = true);
			opened = { path: target.pathname, view: view.default, data: answer.data };
		} catch {
			if (mine === request) failed = true;
		}
	}

	function show(target: URL) {
		const from = settingsPopup.url;
		settingsPopup.url = target;
		settingsPopup.unsaved = false;
		settingsPopup.reload = () => (settingsPopup.url ? read(settingsPopup.url) : Promise.resolve());
		if (from?.pathname !== target.pathname) opened = null;
		void read(target);
	}

	function open(target: URL) {
		const to = target.pathname === '/settings' ? new URL(ACCOUNT, target) : target;
		const href = to.pathname + to.search + to.hash;
		if (settingsPopup.url) replaceState(href, page.state);
		else {
			returnTo = document.activeElement as HTMLElement | null;
			pushState(href, page.state);
		}
		show(to);
	}

	function closed() {
		if (!settingsPopup.url) return;
		request++;
		settingsPopup.url = null;
		settingsPopup.reload = null;
		settingsPopup.unsaved = false;
		opened = null;
		void tick().then(() => returnTo?.isConnected && returnTo.focus({ preventScroll: true }));
	}

	function follow() {
		if (direct || phone) return closed();
		const here = new URL(location.href);
		if (!isSettingsPath(here.pathname)) return closed();
		if (here.href !== settingsPopup.url?.href) show(here);
	}

	const leave = () => (settingsPopup.url ? history.back() : void goto('/'));

	function guard(go: () => void) {
		if (settingsPopup.unsaved) asking = { go };
		else go();
	}

	const close = () => guard(leave);

	function discard() {
		const go = asking?.go;
		asking = null;
		settingsPopup.unsaved = false;
		go?.();
	}

	beforeNavigate((navigation) => {
		const to = navigation.to;
		if (phone || navigation.willUnload || !to || navigation.type === 'popstate') return;
		const toSettings = !!to.route.id?.startsWith('/(app)/settings');
		if (settingsPopup.unsaved && shown && to.url.pathname !== url.pathname) {
			navigation.cancel();
			asking = { go: () => (toSettings && !direct ? open(to.url) : void goto(to.url)) };
			return;
		}
		if (!toSettings || direct) return;
		navigation.cancel();
		open(to.url);
	});

	afterNavigate(follow);

	onMount(() => {
		const back = () => {
			if (settingsPopup.url && settingsPopup.unsaved && !isSettingsPath(location.pathname)) {
				const kept = settingsPopup.url;
				pushState(kept.pathname + kept.search, page.state);
				asking = { go: () => history.back() };
				return;
			}
			setTimeout(follow);
		};
		window.addEventListener('popstate', back);
		return () => {
			window.removeEventListener('popstate', back);
			settingsPopup.url = null;
			settingsPopup.reload = null;
		};
	});

	$effect(() => {
		if (phone && settingsPopup.url) {
			const href = settingsPopup.url.pathname + settingsPopup.url.search;
			closed();
			void goto(href, { replaceState: true });
		}
	});

	$effect(() => {
		if (shown) panel?.focus({ preventScroll: true });
	});

	let home = $state.raw<{ view: Component<Record<string, unknown>>; data: Record<string, unknown> } | null>(null);
	$effect(() => {
		if (!direct || phone || home) return;
		void Promise.all([preloadData('/'), import('./+page.svelte')])
			.then(([answer, view]) => {
				if (answer.type === 'loaded' && answer.status === 200) home = { view: view.default as unknown as Component<Record<string, unknown>>, data: answer.data };
			})
			.catch(() => {});
	});

	const DRAFT = 'input:not([type]), input[type="text"], input[type="email"], input[type="url"], textarea';
	function noteDraft(event: Event) {
		const field = event.target as HTMLElement;
		if (field.matches(DRAFT) && !field.closest('dialog, [role="dialog"] [role="dialog"], [data-no-draft], [role="search"], [role="combobox"]')) settingsPopup.unsaved = true;
	}

	const FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

	function onkeydown(event: KeyboardEvent) {
		if (!shown || event.defaultPrevented || asking) return;
		if (document.querySelector('dialog[open], .nv-dlg-backdrop')) return;
		if (event.key === 'Escape') {
			event.preventDefault();
			close();
			return;
		}
		if (event.key === 'Tab' && panel) {
			const nodes = [...panel.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((el) => el.offsetParent !== null || el.getClientRects().length > 0);
			if (nodes.length === 0) return;
			const first = nodes[0];
			const last = nodes[nodes.length - 1];
			const active = document.activeElement as HTMLElement | null;
			if (event.shiftKey) {
				if (!active || !panel.contains(active) || active === first) {
					event.preventDefault();
					last.focus();
				}
			} else if (!active || !panel.contains(active) || active === last) {
				event.preventDefault();
				first.focus();
			}
		}
	}

	const workspace = $derived(workspaces.find((one) => one.id === workspaceId) ?? workspaces.find((one) => one.chosen) ?? workspaces[0]);
	const rows = $derived<Row[]>([
		{ href: ACCOUNT, icon: User, label: m.settings_account() },
		{ href: '/settings/preferences', icon: SlidersHorizontal, label: m.settings_preferences() },
		{ href: '/settings/notifications', icon: Bell, label: m.settings_notifications() },
		{ href: '/settings/crew', icon: Users, label: m.settings_crew() },
		{ href: '/settings/skills', icon: Lightbulb, label: m.skill_title() },
		{ href: '/settings/memory', icon: Brain, label: m.settings_memory_short() },
		{ href: '/settings/connections', icon: Plug, label: m.settings_connections() },
		{ href: '/settings/models', icon: Cpu, label: m.settings_models_keys() },
		...(workspace ? [{ href: `/settings/workspaces/${workspace.id}`, icon: Building2, label: m.settings_workspace_settings() }] : []),
		{ href: '/settings/plan', icon: CreditCard, label: m.settings_plan(), meta: plan },
	]);
	const current = (href: string) => url.pathname === href || (href.startsWith('/settings/workspaces/') && url.pathname.startsWith('/settings/workspaces'));
	const initials = $derived(
		person.name
			.split(/\s+/)
			.filter(Boolean)
			.slice(0, 2)
			.map((word) => word.charAt(0).toUpperCase())
			.join(''),
	);
	const HomeView = $derived(home?.view);
	const View = $derived(opened?.view);
</script>

<svelte:window {onkeydown} />

{#snippet link(row: Row)}
	<a class="sp-row" href={row.href} data-sveltekit-noscroll aria-current={current(row.href) ? 'page' : undefined}>
		<Icon icon={row.icon} size={16} />
		<span class="sp-label">{row.label}</span>
		{#if row.meta}<span class="sp-meta">{row.meta}</span>{/if}
	</a>
{/snippet}

{#if direct && !phone}
	<div class="sp-under" data-nv-root data-theme={theme} inert aria-hidden="true">
		{#if home && HomeView}<HomeView data={home.data} />{/if}
	</div>
{/if}

{#if shown}
	<div class="sp-root" data-nv-root data-theme={theme}>
		<div class="sp-scrim" class:sp-still={direct} role="presentation" onclick={close}></div>
		<div bind:this={panel} class="sp" class:sp-still={direct} role="dialog" aria-modal="true" aria-label={m.settings_nav()} tabindex="-1" data-settings-popup>
			<nav class="sp-nav" aria-label={m.settings_nav()} data-nv-scroll>
				<a class="sp-me" href="/settings/profile" data-sveltekit-noscroll aria-current={current('/settings/profile') ? 'page' : undefined}>
					<span class="sp-face">{#if person.avatar}<img src={person.avatar} alt="" />{:else}{initials}{/if}</span>
					<span class="sp-who"><span class="sp-name">{person.name}</span><span class="sp-edit">{m.settings_edit_profile()}</span></span>
				</a>
				<div class="sp-group">{#each rows as row (row.href)}{@render link(row)}{/each}</div>
				<div class="sp-group sp-last">
					{@render link({ href: '/settings/help', icon: HelpCircle, label: m.account_help() })}
					{@render link({ href: '/settings/legal', icon: Scale, label: m.settings_legal() })}
					<button type="button" class="sp-row" onclick={() => guard(onSignOut)}><Icon icon={LogOut} size={16} /><span class="sp-label">{m.settings_logout()}</span></button>
				</div>
			</nav>
			<div class="sp-main">
				<button type="button" class="sp-close" aria-label={m.settings_close()} title={m.settings_close()} onclick={close}><Icon icon={X} size={16} /></button>
				<div class="sp-body" data-nv-scroll oninput={noteDraft}>
					{#if direct && !loading}
						{@render section()}
					{:else if !direct && opened && View && opened.path === url.pathname}
						{#key opened.path}<View data={opened.data} form={null} />{/key}
					{:else if failed}
						<div class="sp-wait">
							<StateBanner kind="error" title={m.settings_section_failed()} detail={m.settings_section_failed_body()} actionLabel={m.action_retry()} onAction={() => settingsPopup.url && void read(settingsPopup.url)} />
						</div>
					{:else}
						<div class="sp-wait" role="status" aria-busy="true" aria-label={m.app_loading()}>
							<Skeleton shape="line" width="160px" height="24px" />
							{#each [0, 1, 2, 3, 4] as row (row)}<Skeleton shape="line" width="100%" height="44px" />{/each}
						</div>
					{/if}
				</div>
			</div>
		</div>
		<Dialog open={asking !== null} title={m.settings_unsaved_title()} size="sm" onclose={() => (asking = null)}>
			<p class="sp-ask">{m.settings_unsaved_body()}</p>
			{#snippet footer()}
				<Button onclick={() => (asking = null)}>{m.settings_unsaved_keep()}</Button>
				<Button variant="danger" onclick={discard}>{m.settings_unsaved_discard()}</Button>
			{/snippet}
		</Dialog>
	</div>
{/if}

<style>
	.sp-under {
		position: fixed;
		inset: 0;
		background: var(--nv-bg);
	}

	.sp-root {
		position: fixed;
		inset: 0;
		z-index: 60;
		display: grid;
		place-items: center;
		padding: 24px;
		background: transparent;
		font-family: var(--nv-font-sans);
	}

	.sp-scrim {
		position: absolute;
		inset: 0;
		background: var(--nv-scrim);
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.sp {
		position: relative;
		display: grid;
		width: min(1040px, 100%);
		height: min(740px, 100%);
		grid-template-columns: 232px minmax(0, 1fr);
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-xl);
		outline: 0;
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-float);
		color: var(--nv-text);
		transition:
			opacity var(--nv-dur-base) var(--nv-ease-out),
			transform var(--nv-dur-base) var(--nv-ease-out);
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.sp-scrim:not(.sp-still) {
				opacity: 0;
			}

			.sp:not(.sp-still) {
				opacity: 0;
				transform: scale(0.98);
			}
		}
	}

	.sp-nav {
		display: flex;
		min-height: 0;
		flex-direction: column;
		gap: 14px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 12px 10px;
		background: var(--nv-rail);
	}

	.sp-group {
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.sp-last {
		margin-top: auto;
	}

	.sp-row,
	.sp-me {
		display: flex;
		width: 100%;
		flex-shrink: 0;
		align-items: center;
		gap: 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		text-align: start;
		text-decoration: none;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.sp-row {
		min-height: 34px;
		padding: 0 10px;
		font-size: var(--nv-text-md);
	}

	.sp-me {
		padding: 8px 10px;
	}

	.sp-row[aria-current='page'],
	.sp-me[aria-current='page'] {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.sp-label,
	.sp-name {
		overflow: hidden;
		min-width: 0;
		flex: 1;
		color: var(--nv-text);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.sp-meta,
	.sp-edit {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.sp-who {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		line-height: 1.35;
	}

	.sp-name {
		font-size: var(--nv-text-md);
		font-weight: var(--nv-weight-medium);
	}

	.sp-face {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium);
		width: 36px;
		height: 36px;
		border-radius: var(--nv-r-pill);
		font-size: var(--nv-text-sm);
	}

	.sp-face img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.sp-main {
		position: relative;
		display: flex;
		min-width: 0;
		min-height: 0;
		flex-direction: column;
	}

	.sp-close {
		position: absolute;
		z-index: 3;
		top: 12px;
		inset-inline-end: 12px;
		display: inline-flex;
		width: 32px;
		height: 32px;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.sp-body {
		min-height: 0;
		flex: 1;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.sp-body :global(aside) {
		display: none;
	}

	.sp-wait {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 16px 32px 32px;
	}

	.sp-ask {
		margin: 0;
		font-size: var(--nv-text-md);
		color: var(--nv-text-2);
	}

	.sp:focus-visible {
		outline: 0;
	}

	:is(.sp-row, .sp-me, .sp-close):focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) and (pointer: fine) {
		:is(.sp-row, .sp-me, .sp-close):hover {
			background: var(--nv-surface-hover);
		}
	}

	@media (pointer: coarse) {
		.sp-row,
		.sp-close {
			min-height: 44px;
		}

		.sp-close {
			width: 44px;
		}
	}

	@media (max-width: 900px) {
		.sp {
			grid-template-columns: 208px minmax(0, 1fr);
		}
	}

	@media (max-width: 767.98px) {
		.sp-root {
			padding: 0;
		}

		.sp {
			height: 100%;
			grid-template-columns: minmax(0, 1fr);
			border: 0;
			border-radius: 0;
		}

		.sp-nav {
			display: none;
		}
	}
</style>
