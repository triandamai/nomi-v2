<script lang="ts">
	import { ArrowUp, ArrowUpRight, Check, ChevronDown, Globe, Layers, MessageSquare, Mic, Moon, Paperclip, Plus, Presentation, Search, Settings, Sun, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import { COMMUNITY_BUILDS, type CommunityBuild, type NomiRedesignStore } from '../store.svelte';
	import ModelPicker from '../components/ModelPicker.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let draft = $state('');
	let composerEl = $state<HTMLTextAreaElement>();
	let composerMode = $state<'auto' | 'web' | 'presentation' | 'chat'>('auto');
	let attached = $state<string[]>([]);
	let wsOpen = $state(false);
	let appsMenuOpen = $state(false);
	let scrolled = $state(false);
	let communityCategory = $state<'All' | CommunityBuild['category']>('All');

	const QUICK_PROMPTS: { label: string; prompt: string; agent: CrewId; mode: 'web' | 'chat' | 'presentation' }[] = [
		{
			label: 'Kasir warung kopi & QRIS',
			prompt: 'Bangun aplikasi kasir tablet & pre-order QRIS untuk warung kopi lengkap dengan struk digital.',
			agent: 'koda',
			mode: 'web',
		},
		{
			label: 'Rekap mutasi BCA bulan ini',
			prompt: 'Rekap mutasi BCA bulan ini, kelompokkan pemasukan QRIS, dan tandai invoice jatuh tempo.',
			agent: 'dana',
			mode: 'chat',
		},
		{
			label: 'Deck promo menu kopi susu',
			prompt: 'Buat 6 slide deck promo menu Matcha Oat Latte lengkap dengan QR untuk meja kasir.',
			agent: 'sora',
			mode: 'presentation',
		},
	];

	const ctaLabel = $derived(
		composerMode === 'web'
			? 'Build app'
			: composerMode === 'presentation'
				? 'Create deck'
				: 'Ask Nomi',
	);

	const visibleCommunity = $derived(
		communityCategory === 'All'
			? COMMUNITY_BUILDS
			: COMMUNITY_BUILDS.filter((item) => item.category === communityCategory),
	);

	function categoryCount(cat: CommunityBuild['category']): number {
		return COMMUNITY_BUILDS.filter((item) => item.category === cat).length;
	}

	function addSampleFile() {
		const next = attached.includes('bca-sep-2026.pdf') ? 'menu-foto.png' : 'bca-sep-2026.pdf';
		if (!attached.includes(next)) attached = [...attached, next];
	}

	function submit() {
		const text = draft.trim();
		if (!text) return;
		const looksLikeBuild = /\b(build|bangun|buat|app|aplikasi|website|toko|kasir|landing|portfolio)\b/i.test(text);
		if (composerMode === 'web' || (composerMode === 'auto' && looksLikeBuild)) {
			const name = text.split(' ').slice(0, 3).join(' ');
			store.startNewApp(name, 'web', text);
		} else if (composerMode === 'presentation') {
			const name = text.split(' ').slice(0, 3).join(' ');
			store.startNewApp(name, 'presentation', text);
		} else {
			store.startNewChat(text, 'nomi', attached);
		}
		draft = '';
		attached = [];
	}

	function pickPrompt(item: (typeof QUICK_PROMPTS)[number]) {
		draft = item.prompt;
		composerMode = item.mode;
		composerEl?.focus();
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			submit();
		}
	}

	function remixCommunity(item: CommunityBuild) {
		store.startNewApp(item.name, 'web', item.prompt);
	}
</script>

<div
	class="home-page"
	data-nv-scroll
	onscroll={(e) => (scrolled = e.currentTarget.scrollTop > 12)}
>
	<div class="hero-wash" data-nv-aura-backdrop aria-hidden="true"></div>
	<header class="home-topbar" data-scrolled={scrolled}>
		<div class="ws-wrap">
			<button
				type="button"
				class="ws-trigger"
				aria-expanded={wsOpen}
				aria-haspopup="menu"
				onclick={() => {
					wsOpen = !wsOpen;
					appsMenuOpen = false;
				}}
			>
				<span class="ws-dot" aria-hidden="true"></span>
				<span class="ws-label">{store.activeWorkspace}</span>
				<Icon icon={ChevronDown} size={13} />
			</button>

			{#if wsOpen}
				<div class="ws-menu" role="menu">
					<span class="pop-head">Workspaces</span>
					{#each store.workspaces as ws (ws.name)}
						<button
							type="button"
							role="menuitem"
							class="ws-item"
							data-active={store.activeWorkspace === ws.name}
							onclick={() => {
								store.activeWorkspace = ws.name;
								wsOpen = false;
								store.toast(`Switched to ${ws.name}`, ws.meta, 'info');
							}}
						>
							<span class="ws-item-copy">
								<span class="ws-item-name">{ws.name}</span>
								<span class="ws-item-meta">{ws.meta}</span>
							</span>
							{#if store.activeWorkspace === ws.name}
								<Icon icon={Check} size={13} />
							{/if}
						</button>
					{/each}
					<button
						type="button"
						role="menuitem"
						class="ws-foot"
						onclick={() => {
							wsOpen = false;
							store.openSettings();
						}}
					>
						<Icon icon={Settings} size={13} />
						<span>Workspace settings</span>
					</button>
				</div>
			{/if}
		</div>

		<div class="top-right">
			<button type="button" class="top-chip top-search-btn" aria-label="Search" onclick={() => (store.searchOpen = true)}>
				<span class="m-only-icon"><Icon icon={Search} size={14} /></span>
				<span class="desk-only">Search</span>
				<kbd class="desk-only">⌘K</kbd>
			</button>

			<button
				type="button"
				class="top-chip m-theme-btn"
				aria-label={store.theme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'}
				onclick={() => store.toggleTheme()}
			>
				<Icon icon={store.theme === 'dark' ? Sun : Moon} size={14} />
			</button>

			<div class="apps-menu-wrap">
				<button
					type="button"
					class="top-chip top-chip-icon"
					aria-expanded={appsMenuOpen}
					aria-haspopup="menu"
					onclick={() => {
						appsMenuOpen = !appsMenuOpen;
						wsOpen = false;
					}}
				>
					<Icon icon={Layers} size={13} />
					<span class="desk-only">My apps</span>
					<span class="chip-count">{store.apps.length}</span>
					<Icon icon={ChevronDown} size={12} />
				</button>

				{#if appsMenuOpen}
					<div class="apps-menu" role="menu">
						<span class="pop-head">Jump to app</span>
						{#each store.apps as app (app.id)}
							<button
								type="button"
								role="menuitem"
								class="apps-item"
								onclick={() => {
									appsMenuOpen = false;
									store.openApp(app.id);
								}}
							>
								<Mascot agent={app.agent} size={16} live={false} />
								<span class="apps-item-copy">
									<span class="apps-item-name">{app.name}</span>
									<span class="apps-item-meta">{app.url}</span>
								</span>
								<span class="apps-st-dot" data-tone={app.status} aria-label={app.status}></span>
							</button>
						{/each}
						<button
							type="button"
							role="menuitem"
							class="ws-foot"
							onclick={() => {
								appsMenuOpen = false;
								store.openAppsList();
							}}
						>
							<span>View all apps</span>
							<Icon icon={ArrowUpRight} size={13} />
						</button>
					</div>
				{/if}
			</div>
		</div>
	</header>

	<div class="home-stage">
		<section class="hero">
			<div class="mascot-bare">
				<span class="mascot-glow" data-nv-aura-halo aria-hidden="true"></span>
				<Mascot agent="nomi" size={96} live mood={draft.trim() ? 'happy' : 'idle'} />
			</div>
			<h1 class="hero-title">What are we building, Budi?</h1>
			<p class="hero-sub">Describe an app to ship, attach a file for your crew, or pick a prompt below.</p>
		</section>

		<section class="composer-wrap">
			<div data-nv-composer data-active={store.streaming}>
				<div class="composer-box" data-nv-composer-inner>
					{#if attached.length > 0}
						<div class="file-row">
							{#each attached as file (file)}
								<span class="file-chip">
									<Icon icon={Paperclip} size={12} />
									<span>{file}</span>
									<button type="button" aria-label="Remove {file}" onclick={() => (attached = attached.filter((f) => f !== file))}>
										<Icon icon={X} size={12} />
									</button>
								</span>
							{/each}
						</div>
					{/if}

					<textarea
						bind:this={composerEl}
						bind:value={draft}
						rows="3"
						{onkeydown}
						placeholder={composerMode === 'web'
							? 'Describe the app, pages, or checkout flow you want Koda to build…'
							: composerMode === 'presentation'
								? 'Describe the deck topic, slides, and audience for Sora…'
								: 'Ask Nomi anything, attach receipts for Dana, or describe an app to build…'}
						aria-label="Prompt"
						class="composer-input"
					></textarea>

					<div class="composer-foot">
						<div class="foot-modes">
							<button type="button" class="foot-pill-icon" onclick={addSampleFile} aria-label="Attach file" title="Attach file or screenshot">
								<Icon icon={Plus} size={14} />
								<span>Attach</span>
							</button>

							<div class="mode-pills" role="radiogroup" aria-label="Prompt output">
								<button
									type="button"
									role="radio"
									aria-checked={composerMode === 'web'}
									class="mode-chip"
									data-active={composerMode === 'web'}
									onclick={() => (composerMode = composerMode === 'web' ? 'auto' : 'web')}
								>
									<Icon icon={Globe} size={12} />
									<span>App</span>
								</button>
								<button
									type="button"
									role="radio"
									aria-checked={composerMode === 'presentation'}
									class="mode-chip"
									data-active={composerMode === 'presentation'}
									onclick={() => (composerMode = composerMode === 'presentation' ? 'auto' : 'presentation')}
								>
									<Icon icon={Presentation} size={12} />
									<span>Deck</span>
								</button>
								<button
									type="button"
									role="radio"
									aria-checked={composerMode === 'chat'}
									class="mode-chip"
									data-active={composerMode === 'chat'}
									onclick={() => (composerMode = composerMode === 'chat' ? 'auto' : 'chat')}
								>
									<Icon icon={MessageSquare} size={12} />
									<span>Chat</span>
								</button>
							</div>
						</div>

						<div class="foot-bar">
							<ModelPicker {store} />

							<div class="foot-right">
								<button
									type="button"
									class="foot-icon"
									aria-label="Voice input"
									title="Voice input"
									onclick={() => store.toast('Voice input ready', 'Speak in Bahasa Indonesia or English', 'info')}
								>
									<Icon icon={Mic} size={14} />
								</button>
								<button
									type="button"
									class="send-cta"
									disabled={!draft.trim()}
									aria-label={ctaLabel}
									onclick={submit}
								>
									<span class="send-cta-label">{ctaLabel}</span>
									<Icon icon={ArrowUp} size={14} />
								</button>
							</div>
						</div>
					</div>
				</div>
			</div>

			<div class="starter-row" aria-label="Quick prompt examples">
				{#each QUICK_PROMPTS as item (item.label)}
					<button type="button" class="starter-chip" onclick={() => pickPrompt(item)}>
						<Mascot agent={item.agent} size={16} live={false} />
						<span>{item.label}</span>
					</button>
				{/each}
			</div>
		</section>

		<section class="community-section" aria-labelledby="comm-heading">
			<div class="community-head">
				<h2 id="comm-heading">From the community</h2>
				<div class="cat-pills" role="tablist" aria-label="Community categories">
					<button
						type="button"
						role="tab"
						aria-selected={communityCategory === 'All'}
						class="cat-pill"
						data-active={communityCategory === 'All'}
						onclick={() => (communityCategory = 'All')}
					>
						<span>All</span>
						<span class="cat-num">{COMMUNITY_BUILDS.length}</span>
					</button>
					{#each ['E-commerce', 'Business', 'Portfolio'] as cat (cat)}
						<button
							type="button"
							role="tab"
							aria-selected={communityCategory === cat}
							class="cat-pill"
							data-active={communityCategory === cat}
							onclick={() => (communityCategory = cat as CommunityBuild['category'])}
						>
							<span>{cat}</span>
							<span class="cat-num">{categoryCount(cat as CommunityBuild['category'])}</span>
						</button>
					{/each}
				</div>
			</div>

			<div class="community-grid">
				{#each visibleCommunity as item (item.id)}
					<button type="button" class="comm-card" onclick={() => remixCommunity(item)}>
						<div class="comm-media">
							<img
								src={item.thumbnail}
								alt="{item.name} preview"
								class="comm-img"
								loading="lazy"
							/>
						</div>
						<div class="comm-meta">
							<span class="comm-name">{item.name}</span>
							<div class="comm-subrow">
								<span class="comm-author">{item.author}</span>
								<span class="comm-tag">{item.category}</span>
							</div>
						</div>
					</button>
				{/each}
			</div>
		</section>
	</div>
</div>

<style>
	.home-page {
		position: relative;
		isolation: isolate;
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		scroll-padding-block-start: var(--nv-topbar-h);
	}

	.home-topbar {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		padding-inline: 18px 20px;
		background: transparent;
		pointer-events: none;
	}

	.ws-wrap,
	.top-right {
		pointer-events: auto;
	}

	.home-topbar[data-scrolled='true'] .ws-trigger {
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		box-shadow: var(--nv-panel-shadow);
		backdrop-filter: blur(10px);
	}

	.ws-wrap {
		position: relative;
	}

	.ws-trigger {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 30px;
		padding-inline: 10px 8px;
		border-radius: 9px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 600;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background 120ms ease, box-shadow 120ms ease;
	}

	@media (hover: hover) {
		.ws-trigger:hover {
			background: var(--nv-surface);
			box-shadow: var(--nv-panel-shadow);
		}
	}

	.ws-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.ws-label {
		letter-spacing: -0.01em;
	}

	.ws-menu {
		position: absolute;
		top: calc(100% + 6px);
		inset-inline-start: 0;
		z-index: 30;
		display: flex;
		width: 240px;
		flex-direction: column;
		gap: 3px;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid transparent;
		background: var(--nv-elevated);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		overscroll-behavior: contain;
	}

	.ws-item,
	.ws-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		width: 100%;
		padding: 7px 9px;
		border-radius: 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 12.5px;
		text-align: start;
		cursor: pointer;
	}

	@media (hover: hover) {
		.ws-item:hover,
		.ws-foot:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ws-item[data-active='true'] {
		background: var(--nv-surface-2);
	}

	.ws-item-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 1px;
	}

	.ws-item-name {
		font-weight: 600;
	}

	.ws-item-meta {
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.ws-foot {
		justify-content: flex-start;
		margin-top: 3px;
		padding-top: 9px;
		border-top: 1px solid var(--nv-border);
		border-radius: 0 0 8px 8px;
		color: var(--nv-text-2);
	}

	.top-right {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.top-chip {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding-inline: 11px;
		border-radius: 9px;
		border: 1px solid transparent;
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		box-shadow: var(--nv-panel-shadow);
		-webkit-tap-highlight-color: transparent;
		transition: color 120ms ease, background 120ms ease;
	}

	.top-chip-icon {
		padding-inline: 9px 10px;
	}

	.chip-count {
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.apps-menu-wrap {
		position: relative;
	}

	.apps-menu {
		position: absolute;
		top: calc(100% + 6px);
		inset-inline-end: 0;
		z-index: 30;
		display: flex;
		width: 272px;
		flex-direction: column;
		gap: 3px;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid transparent;
		background: var(--nv-elevated);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		overscroll-behavior: contain;
	}

	.apps-item {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		padding: 8px 9px;
		border-radius: 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 12.5px;
		text-align: start;
		cursor: pointer;
	}

	@media (hover: hover) {
		.apps-item:hover {
			background: var(--nv-surface-hover);
		}
	}

	.apps-item-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.apps-item-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 600;
	}

	.apps-item-meta {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.apps-st-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: 999px;
		background: var(--nv-text-3);
	}

	.apps-st-dot[data-tone='live'] {
		background: var(--nv-accent);
	}

	.apps-st-dot[data-tone='building'] {
		background: var(--nv-warn);
	}

	@media (hover: hover) {
		.top-chip:hover {
			color: var(--nv-text);
			background: var(--nv-surface-hover);
		}
	}

	.top-chip kbd {
		font-family: inherit;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.home-stage {
		position: relative;
		isolation: isolate;
		display: flex;
		width: 100%;
		max-width: 920px;
		margin: 0 auto;
		flex-direction: column;
		align-items: center;
		gap: 28px;
		padding: 64px 28px 64px;
	}

	.hero-wash {
		position: absolute;
		top: -48px;
		left: 50%;
		z-index: -1;
		width: min(860px, 100%);
		height: 400px;
		transform: translateX(-50%);
		border-radius: 999px;
		filter: blur(64px);
		opacity: var(--nv-aura-wash-opacity);
		pointer-events: none;
	}

	.hero {
		display: flex;
		flex-direction: column;
		align-items: center;
		text-align: center;
		gap: 14px;
	}

	.mascot-bare {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.mascot-glow {
		position: absolute;
		inset: -38px;
		z-index: -1;
		border-radius: 999px;
		opacity: 0.42;
		pointer-events: none;
	}

	.hero-title {
		margin: 0;
		font-size: 30px;
		font-weight: 600;
		letter-spacing: -0.025em;
		line-height: 1.2;
		text-wrap: balance;
	}

	.hero-sub {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.composer-wrap {
		display: flex;
		width: 100%;
		max-width: 720px;
		flex-direction: column;
		gap: 12px;
	}

	.composer-box {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px 18px 13px;
	}

	.file-row {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.file-chip {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 8px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
	}

	.file-chip button {
		display: inline-flex;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		padding: 0;
	}

	.composer-input {
		width: 100%;
		resize: none;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 15px;
		line-height: 1.5;
		outline: none;
	}

	.composer-input::placeholder {
		color: var(--nv-text-3);
	}

	.composer-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding-top: 10px;
		border-top: 1px solid var(--nv-border);
	}

	.foot-modes {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.foot-bar {
		display: flex;
		flex: 1;
		min-width: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.foot-right {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.foot-pill-icon {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding-inline: 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.foot-pill-icon:hover {
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
	}

	.mode-pills {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 2px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.mode-chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 24px;
		padding-inline: 8px;
		border-radius: 6px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.mode-chip:hover {
		color: var(--nv-text);
	}

	.mode-chip[data-active='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.foot-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: 8px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.foot-icon:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.send-cta {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding-inline: 13px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
		transition: opacity 120ms ease, transform 120ms ease;
	}

	.send-cta:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.send-cta:active:not(:disabled) {
		transform: scale(0.96);
	}

	.starter-row {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 8px;
	}

	.starter-chip {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		min-height: 32px;
		padding-inline: 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: border-color 120ms ease, color 120ms ease, transform 120ms ease;
	}

	.starter-chip:hover {
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		transform: translateY(-1px);
	}

	.pop-head {
		padding: 4px 8px 2px;
		font-size: 10.5px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.community-section {
		container-type: inline-size;
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 18px;
		padding-top: 36px;
	}

	.community-head {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 10px;
	}

	.community-head h2 {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.cat-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.cat-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 30px;
		padding-inline: 11px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: border-color 120ms ease, color 120ms ease, background 120ms ease;
	}

	.cat-pill:hover {
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
	}

	.cat-num {
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.cat-pill[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 600;
	}

	.community-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 20px;
	}

	.comm-card {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 10px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.comm-media {
		position: relative;
		width: 100%;
		aspect-ratio: 16 / 9;
		overflow: hidden;
		border-radius: 12px;
		background: var(--nv-surface);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
		transition: transform 140ms ease, box-shadow 140ms ease;
	}

	@media (hover: hover) {
		.comm-card:hover .comm-media {
			transform: translateY(-2px);
			box-shadow: var(--nv-shadow-card);
		}
	}

	.comm-img {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top center;
	}

	.comm-meta {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
		padding-inline: 2px;
	}

	.comm-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13.5px;
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.comm-subrow {
		display: flex;
		min-width: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.comm-author {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.comm-tag {
		flex-shrink: 0;
		padding: 2px 7px;
		border-radius: 6px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 11px;
		color: var(--nv-text-2);
	}

	@container (max-width: 680px) {
		.community-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@container (max-width: 440px) {
		.community-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	.m-only-icon,
	.m-theme-btn {
		display: none;
	}

	@media (max-width: 768px) {
		.desk-only {
			display: none;
		}

		.m-only-icon,
		.m-theme-btn {
			display: inline-flex;
			align-items: center;
			justify-content: center;
		}

		.top-search-btn,
		.m-theme-btn {
			width: 38px;
			height: 38px;
			padding-inline: 0;
			justify-content: center;
		}

		.ws-trigger,
		.top-chip-icon {
			min-height: 38px;
		}

		.home-topbar {
			padding-inline: 14px;
		}

		.home-stage {
			padding: 16px 14px 28px;
		}

		.hero {
			gap: 10px;
			padding-bottom: 18px;
		}

		.hero-title {
			font-size: 25px;
		}

		.hero-sub {
			font-size: 13.5px;
		}

		.composer-box {
			padding: 12px 12px 10px;
			gap: 10px;
		}

		.composer-input {
			font-size: 16px;
		}

		.composer-foot {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
			padding-top: 8px;
		}

		.foot-modes {
			width: 100%;
			gap: 6px;
		}

		.foot-pill-icon span {
			display: none;
		}

		.foot-pill-icon {
			width: 36px;
			height: 36px;
			padding-inline: 0;
			justify-content: center;
		}

		.mode-chip {
			min-height: 30px;
			padding-inline: 9px;
		}

		.foot-icon {
			width: 36px;
			height: 36px;
		}

		.foot-bar {
			width: 100%;
			justify-content: space-between;
			gap: 6px;
		}

		.send-cta {
			width: 38px;
			height: 38px;
			padding-inline: 0;
			justify-content: center;
		}

		.send-cta-label {
			display: none;
		}

		.starter-row {
			flex-wrap: nowrap;
			justify-content: flex-start;
			overflow-x: auto;
			padding-bottom: 4px;
			scrollbar-width: none;
		}

		.starter-chip {
			flex-shrink: 0;
		}

		.community-section {
			padding-top: 24px;
			gap: 14px;
		}

		.cat-pills {
			flex-wrap: nowrap;
			overflow-x: auto;
			width: 100%;
			scrollbar-width: none;
		}

		.cat-pill {
			flex-shrink: 0;
		}
	}
</style>
