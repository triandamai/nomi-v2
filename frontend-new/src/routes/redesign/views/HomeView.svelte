<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { ArrowUp, ArrowUpRight, AtSign, Bell, Check, ChevronDown, Equal, Globe, Layers, Lock, MessageSquare, Mic, Moon, Paperclip, Plus, Presentation, Search, Settings, Sun, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import FileChip from '$lib/ui/blocks/FileChip.svelte';
	import { m } from '$lib/paraglide/messages';
	import { withMention } from '$lib/adapters/chat';
	import { VoiceDictation } from '$lib/chat/voice.svelte';
	import FileDropOverlay from '$lib/chat/FileDropOverlay.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import type { AgentShapeName, AgentTone } from '$lib/ds/agents/shapes';
	import { COMMUNITY_BUILDS, type CommunityBuild, type NomiRedesignStore } from '../store.svelte';
	import ModelPicker from '../components/ModelPicker.svelte';

	type MentionCrewRow = {
		agent?: CrewId;
		look?: CrewId;
		shape?: AgentShapeName;
		tone?: AgentTone;
		name: string;
		role: string;
	};

	type Props = {
		store: NomiRedesignStore;
		crew?: MentionCrewRow[];
		unread?: number;
		onOpenDrawer?: () => void;
	};
	let { store, crew = [], unread = 0, onOpenDrawer }: Props = $props();

	const HIDDEN_CREW = new Set<string>(['personality', 'supervisor']);
	const voice = new VoiceDictation();

	let draft = $state('');
	let composerEl = $state<HTMLTextAreaElement>();
	let composerMode = $state<'auto' | 'web' | 'presentation' | 'chat'>('auto');
	let attached = $state<string[]>([]);
	let picker = $state<HTMLInputElement>();
	let toNomi = $state(false);
	const recipient = $derived(toNomi || !store.startsWith || store.startsWith === 'nomi' ? null : (store.crew.find((member) => member.id === store.startsWith) ?? null));
	let wsOpen = $state(false);
	let wsWrapEl = $state<HTMLDivElement>();
	let appsMenuOpen = $state(false);
	let appsWrapEl = $state<HTMLDivElement>();
	let summonOpen = $state(false);
	let summonWrapEl = $state<HTMLDivElement>();
	let mention = $state<{ start: number; query: string } | null>(null);
	let mentionIndex = $state(0);
	let scrolled = $state(false);
	let dragDepth = $state(0);
	const draggingFiles = $derived(dragDepth > 0 && Boolean(store.uploads));
	let communityCategory = $state<'All' | CommunityBuild['category']>('All');

	const mentionRoster = $derived.by(() => {
		const source: { agent: CrewId; shape?: AgentShapeName; tone?: AgentTone; name: string; role: string }[] =
			crew.length > 0
				? crew
						.filter((row) => !row.agent || !HIDDEN_CREW.has(row.agent))
						.map((row) => ({
							agent: row.agent ?? row.look ?? 'koda',
							shape: row.shape,
							tone: row.tone,
							name: row.name,
							role: row.role,
						}))
				: store.crew
						.filter((row) => !HIDDEN_CREW.has(row.id))
						.map((row) => ({
							agent: row.id,
							name: row.name,
							role: row.role,
						}));
		return source;
	});

	const inlineMentions = $derived(
		mention
			? mentionRoster.filter((opt) => opt.name.toLowerCase().startsWith(mention!.query.toLowerCase()))
			: [],
	);

	$effect(() => {
		if (!wsOpen && !appsMenuOpen && !summonOpen) return;
		const onPointerDown = (event: PointerEvent) => {
			const target = event.target as Node;
			if (wsOpen && wsWrapEl && !wsWrapEl.contains(target)) wsOpen = false;
			if (appsMenuOpen && appsWrapEl && !appsWrapEl.contains(target)) appsMenuOpen = false;
			if (summonOpen && summonWrapEl && !summonWrapEl.contains(target)) summonOpen = false;
		};
		const onKey = (event: KeyboardEvent) => {
			if (event.key === 'Escape') {
				wsOpen = false;
				appsMenuOpen = false;
				summonOpen = false;
				mention = null;
			}
		};
		document.addEventListener('pointerdown', onPointerDown, true);
		window.addEventListener('keydown', onKey);
		return () => {
			document.removeEventListener('pointerdown', onPointerDown, true);
			window.removeEventListener('keydown', onKey);
		};
	});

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

	const starters = $derived(store.demo ? store.demo.starters.map((item) => ({ ...item, mode: 'web' as const })) : QUICK_PROMPTS);

	const ctaLabel = $derived(
		store.demo || composerMode === 'web'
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

	function attach() {
		if (store.uploads) picker?.click();
		else addSampleFile();
	}

	function pickFiles(event: Event & { currentTarget: HTMLInputElement }) {
		const files = event.currentTarget.files;
		if (files?.length) store.uploads?.add([...files]);
		event.currentTarget.value = '';
	}

	function hasFilesDrag(event: DragEvent): boolean {
		return Boolean(store.uploads && event.dataTransfer?.types && Array.from(event.dataTransfer.types).includes('Files'));
	}

	function onHomeDragEnter(event: DragEvent) {
		if (!hasFilesDrag(event)) return;
		event.preventDefault();
		dragDepth += 1;
	}

	function onHomeDragOver(event: DragEvent) {
		if (!hasFilesDrag(event)) return;
		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = 'copy';
	}

	function onHomeDragLeave(event: DragEvent) {
		if (!hasFilesDrag(event)) return;
		event.preventDefault();
		dragDepth = Math.max(0, dragDepth - 1);
	}

	function onHomeDrop(event: DragEvent) {
		dragDepth = 0;
		if (!store.uploads) return;
		const files = event.dataTransfer?.files;
		if (!files?.length) return;
		event.preventDefault();
		store.uploads.add([...files]);
	}

	function addSampleFile() {
		const next = attached.includes('bca-sep-2026.pdf') ? 'menu-foto.png' : 'bca-sep-2026.pdf';
		if (!attached.includes(next)) attached = [...attached, next];
	}

	function submit() {
		const text = draft.trim();
		if (!text || store.uploadsBlocked) return;
		const withFiles = (store.uploads?.uploaded.length ?? 0) > 0;
		const looksLikeBuild = !withFiles && /\b(build|bangun|buat|app|aplikasi|website|toko|kasir|landing|portfolio)\b/i.test(text);
		if (composerMode === 'web' || (composerMode === 'auto' && looksLikeBuild)) {
			const name = text.split(' ').slice(0, 3).join(' ');
			store.startNewApp(name, 'web', text);
		} else if (composerMode === 'presentation') {
			const name = text.split(' ').slice(0, 3).join(' ');
			store.startNewApp(name, 'presentation', text);
		} else {
			store.startNewChat(recipient ? withMention(text, recipient.name) : text, 'nomi', attached);
		}
		draft = '';
		attached = [];
	}

	$effect(() => {
		if (store.composerFocus === 0) return;
		untrack(() => {
			if (store.composerPrefill) draft = store.composerPrefill;
			store.composerPrefill = '';
		});
		void tick().then(() => {
			composerEl?.focus();
			composerEl?.setSelectionRange(draft.length, draft.length);
		});
	});

	function pickPrompt(item: (typeof QUICK_PROMPTS)[number]) {
		draft = item.prompt;
		composerMode = item.mode;
		composerEl?.focus();
	}

	function findInlineMention() {
		if (!composerEl) return;
		const before = draft.slice(0, composerEl.selectionStart ?? draft.length);
		const match = /(^|\s)@(\w*)$/.exec(before);
		mention = match ? { start: before.length - match[2].length - 1, query: match[2] } : null;
		mentionIndex = 0;
	}

	function pickInlineMention(opt: { name: string }) {
		if (!mention || !composerEl) return;
		const caret = composerEl.selectionStart ?? draft.length;
		const inserted = `@${opt.name} `;
		draft = draft.slice(0, mention.start) + inserted + draft.slice(caret);
		const at = mention.start + inserted.length;
		mention = null;
		requestAnimationFrame(() => {
			composerEl?.focus();
			composerEl?.setSelectionRange(at, at);
		});
	}

	function summonCrew(opt: { name: string }) {
		summonOpen = false;
		const tag = `@${opt.name} `;
		if (!draft.toLowerCase().includes(`@${opt.name.toLowerCase()}`)) {
			draft = draft.trim().length > 0 ? `${tag}${draft}` : tag;
		}
		requestAnimationFrame(() => {
			if (!composerEl) return;
			composerEl.focus();
			composerEl.setSelectionRange(draft.length, draft.length);
		});
	}

	$effect(() => () => voice.abort());

	function toggleVoice() {
		voice.toggle(draft, (nextDraft) => {
			draft = nextDraft;
			if (!window.matchMedia('(pointer: coarse)').matches) {
				requestAnimationFrame(() => composerEl?.focus());
			}
		});
	}

	function onkeydown(event: KeyboardEvent) {
		if (inlineMentions.length > 0) {
			if (event.key === 'ArrowDown') {
				event.preventDefault();
				mentionIndex = (mentionIndex + 1) % inlineMentions.length;
				return;
			}
			if (event.key === 'ArrowUp') {
				event.preventDefault();
				mentionIndex = (mentionIndex - 1 + inlineMentions.length) % inlineMentions.length;
				return;
			}
			if (event.key === 'Enter' || event.key === 'Tab') {
				event.preventDefault();
				pickInlineMention(inlineMentions[mentionIndex]);
				return;
			}
			if (event.key === 'Escape') {
				event.preventDefault();
				mention = null;
				return;
			}
		}
		if (event.key === 'Enter' && !event.shiftKey && (store.enterSends || event.metaKey || event.ctrlKey)) {
			event.preventDefault();
			submit();
		}
	}

	function remixCommunity(item: CommunityBuild) {
		store.startNewApp(item.name, 'web', item.prompt);
	}
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	class="home-page"
	data-nv-scroll
	onscroll={(e) => (scrolled = e.currentTarget.scrollTop > 12)}
	ondragenter={onHomeDragEnter}
	ondragover={onHomeDragOver}
	ondragleave={onHomeDragLeave}
	ondrop={onHomeDrop}
>
	<FileDropOverlay active={draggingFiles} scope="viewport" />
	<div class="hero-wash" data-nv-aura-backdrop aria-hidden="true"></div>
	<header class="home-topbar" data-scrolled={scrolled} data-has-drawer={onOpenDrawer && !store.demo ? 'true' : undefined}>
		{#if onOpenDrawer && !store.demo}
			<div class="m-top-left">
				<button
					type="button"
					class="m-glass-circle"
					aria-label="Open navigation menu"
					onclick={() => onOpenDrawer()}
				>
					<Icon icon={Equal} size={18} />
					{#if unread > 0}
						<span class="m-unread-dot" aria-label="{unread} unread"></span>
					{/if}
				</button>
			</div>
		{/if}
		{#if store.demo}
			<span class="ws-trigger demo-badge"><span class="ws-dot" aria-hidden="true"></span><span class="ws-label">Demo</span></span>
		{:else}
		<div class="ws-wrap" bind:this={wsWrapEl}>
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
								wsOpen = false;
								store.switchWorkspace(ws.name);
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

		{/if}
		<div class="top-right">
			{#if !store.demo}
			<a href="/inbox" class="m-glass-circle m-inbox-link" aria-label={unread > 0 ? `Inbox (${unread} unread)` : 'Inbox'}>
				<Icon icon={Bell} size={18} />
				{#if unread > 0}
					<span class="m-unread-dot" aria-hidden="true"></span>
				{/if}
			</a>
			<button type="button" class="top-chip top-search-btn" aria-label="Search" onclick={() => (store.searchOpen = true)}>
				<span class="m-only-icon"><Icon icon={Search} size={18} /></span>
				<span class="desk-only">Search</span>
				<kbd class="desk-only">⌘K</kbd>
			</button>
			{/if}

			<button
				type="button"
				class="top-chip m-theme-btn"
				aria-label={store.theme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'}
				onclick={() => store.toggleTheme()}
			>
				<Icon icon={store.theme === 'dark' ? Sun : Moon} size={14} />
			</button>

			{#if store.demo}
				<a class="top-chip demo-join" href={store.demo.waitlist}>Join the waitlist</a>
			{:else}
			<div class="apps-menu-wrap" bind:this={appsWrapEl}>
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
						{#if store.apps.length === 0}
							<p class="apps-empty">No apps built yet. Describe one below or open Apps.</p>
						{:else}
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
						{/if}
						<button
							type="button"
							role="menuitem"
							class="ws-foot"
							onclick={() => {
								appsMenuOpen = false;
								store.openAppsList();
							}}
						>
							<span>{store.apps.length === 0 ? 'New app' : 'View all apps'}</span>
							<Icon icon={ArrowUpRight} size={13} />
						</button>
					</div>
				{/if}
			</div>
			{/if}
		</div>
	</header>

	<div class="home-stage">
		<section class="hero">
			<div class="mascot-bare">
				<span class="mascot-glow" data-nv-aura-halo aria-hidden="true"></span>
				<Mascot agent="nomi" size={96} live mood={draft.trim() ? 'happy' : 'idle'} />
			</div>
			<h1 class="hero-title">{store.demo ? 'What are we building?' : `What are we building, ${store.person.firstName}?`}</h1>
			<p class="hero-sub">{store.demo ? 'Describe the app your business needs. The crew builds it and you publish it to a live link. No sign-up.' : 'Describe an app to ship, attach a file for your crew, or pick a prompt below.'}</p>
		</section>

		<section class="composer-wrap">
			{#if store.demo?.notice}
				<StateBanner kind={store.demo.notice.tone} title={store.demo.notice.title} detail={store.demo.notice.detail} />
			{/if}
			{#if !store.demo?.locked}
			<div data-nv-composer data-active={store.streaming}>
				<div class="composer-box" data-nv-composer-inner>
					{#if store.uploads && store.uploads.chips.length > 0}
						<div class="file-row">
							{#each store.uploads.chips as chip (chip.key)}
								<FileChip
									name={chip.name}
									status={chip.status}
									detail={store.fileDetail(chip)}
									progress={chip.progress}
									removeLabel={m.files_remove()}
									retryLabel={m.files_retry()}
									onremove={() => store.uploads?.remove(chip.key)}
									onretry={() => store.uploads?.retry(chip.key)}
								/>
							{/each}
						</div>
					{:else if attached.length > 0}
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

					{#if recipient}
						<span class="to-chip">
							<Mascot agent={recipient.id} size={16} live={false} />
							<span>To {recipient.name}</span>
							<button type="button" aria-label="Send to Nomi instead" title="Send to Nomi instead" onclick={() => (toNomi = true)}>
								<Icon icon={X} size={12} />
							</button>
						</span>
					{/if}

					{#if inlineMentions.length > 0}
						<div class="home-mention-pop" role="listbox" aria-label="Mention a crew member">
							{#each inlineMentions as opt, idx (opt.name)}
								<button
									type="button"
									role="option"
									aria-selected={idx === mentionIndex}
									class="home-mention-row"
									data-active={idx === mentionIndex}
									onmousedown={(e) => {
										e.preventDefault();
										pickInlineMention(opt);
									}}
								>
									<Mascot agent={opt.agent} shape={opt.shape} tone={opt.tone} size={20} live />
									<span class="home-mention-name">{opt.name}</span>
									<span class="home-mention-role">{opt.role}</span>
								</button>
							{/each}
						</div>
					{/if}

					<textarea
						bind:this={composerEl}
						bind:value={draft}
						rows="3"
						enterkeyhint="send"
						oninput={findInlineMention}
						{onkeydown}
						placeholder={store.demo || composerMode === 'web'
							? 'Describe the app, pages, or checkout flow you want Koda to build…'
							: composerMode === 'presentation'
								? 'Describe the deck topic, slides, and audience for Sora…'
								: 'Ask Nomi anything, attach receipts for Dana, or describe an app to build…'}
						aria-label="Prompt"
						class="composer-input"
					></textarea>

					<div class="composer-foot">
						<div class="foot-modes">
							{#if store.demo}
								<span class="mode-chip" data-active="true"><Icon icon={Lock} size={12} /><span>App</span></span>
							{:else}
							{#if store.uploads}
								<input bind:this={picker} type="file" multiple hidden onchange={pickFiles} />
							{/if}
							<button type="button" class="foot-pill-icon" onclick={attach} aria-label="Attach file" title="Attach file or screenshot">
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
							{/if}
						</div>

						<div class="foot-bar">
							{#if store.demo}
								<span class="demo-model"><Icon icon={Lock} size={12} />{store.currentModelLabel}</span>
							{:else}
							<ModelPicker {store} />
							{/if}

							<div class="foot-right">
								{#if !store.demo && mentionRoster.length > 0}
									<div class="summon-anchor" bind:this={summonWrapEl}>
										<button
											type="button"
											class="foot-icon"
											aria-label="Bring crew into prompt"
											title="Mention a crew member (@)"
											aria-haspopup="menu"
											aria-expanded={summonOpen}
											onclick={() => {
												summonOpen = !summonOpen;
												wsOpen = false;
												appsMenuOpen = false;
											}}
										>
											<Icon icon={AtSign} size={14} />
										</button>
										{#if summonOpen}
											<div class="home-summon-pop" role="menu" aria-label="Mention crew">
												<span class="home-summon-head">Bring into this chat</span>
												{#each mentionRoster as opt (opt.name)}
													<button
														type="button"
														role="menuitem"
														class="home-mention-row"
														onclick={() => summonCrew(opt)}
													>
														<Mascot agent={opt.agent} shape={opt.shape} tone={opt.tone} size={20} live />
														<span class="home-mention-name">{opt.name}</span>
														<span class="home-mention-role">{opt.role}</span>
													</button>
												{/each}
											</div>
										{/if}
									</div>
								{/if}
								{#if !store.demo && store.voiceInput}
								<button
									type="button"
									class="foot-icon"
									data-listening={voice.listening ? 'true' : undefined}
									aria-label={voice.listening ? 'Stop voice input' : 'Voice input'}
									aria-pressed={voice.listening}
									title={voice.listening ? 'Stop voice input' : 'Voice input'}
									onclick={toggleVoice}
								>
									<Icon icon={Mic} size={14} />
								</button>
								{/if}
								<button
									type="button"
									class="send-cta"
									disabled={!draft.trim() || store.streaming || store.uploadsBlocked}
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
			{#if store.uploadHint}
				<p class="upload-hint" role="status">{store.uploadHint}</p>
			{/if}
			<span class="sr-only" aria-live="polite">{store.uploadNote}</span>

			<div class="starter-row" aria-label="Quick prompt examples">
				{#each starters as item (item.label)}
					<button type="button" class="starter-chip" onclick={() => pickPrompt(item)}>
						<Mascot agent={item.agent} size={16} live={false} />
						<span>{item.label}</span>
					</button>
				{/each}
			</div>
			{/if}
			{#if store.demo}
				<div class="demo-quota">
					<span class="demo-track" aria-hidden="true"><span class="demo-fill" style:width={`${(1 - store.demo.budget.share) * 100}%`}></span></span>
					<span>{store.demo.budget.left} of {store.demo.budget.total} demo tokens left</span>
				</div>
				<p class="demo-rules">One project per browser. Demo projects and their live links are deleted after {store.demo.keepDays} days.</p>
			{/if}
		</section>

		{#if !store.demo}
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
		{/if}
	</div>
</div>

<style>
	.demo-badge {
		cursor: default;
	}

	.demo-join {
		background: var(--nv-text);
		color: var(--nv-bg);
		font-weight: 600;
		text-decoration: none;
	}

	.demo-model {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 10px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
	}

	.demo-quota {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		margin-top: 28px;
		color: var(--nv-text-2);
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}

	.demo-track {
		position: relative;
		width: 72px;
		height: 6px;
		overflow: hidden;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.demo-fill {
		position: absolute;
		inset-block: 0;
		inset-inline-start: 0;
		border-radius: inherit;
		background: var(--nv-accent);
	}

	.demo-rules {
		margin: 8px 0 0;
		color: var(--nv-text-3);
		font-size: 13px;
		text-align: center;
	}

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

	.m-top-left,
	.ws-wrap,
	.top-right {
		pointer-events: auto;
	}

	.m-glass-circle {
		position: relative;
		width: 42px;
		height: 42px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 82%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		text-decoration: none;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		flex-shrink: 0;
		box-shadow: var(--nv-shadow-sm);
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.m-top-left,
	.m-inbox-link {
		display: none;
	}

	.m-glass-circle:active {
		transform: scale(0.94);
	}

	.m-unread-dot {
		position: absolute;
		top: 7px;
		right: 7px;
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--nv-accent);
		box-shadow: 0 0 0 2px var(--nv-surface);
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
		position: relative;
		z-index: 15;
		display: flex;
		width: 100%;
		max-width: 720px;
		flex-direction: column;
		gap: 12px;
	}

	.composer-box {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px 18px 13px;
	}

	.apps-empty {
		margin: 0;
		padding: 8px 10px 10px;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.summon-anchor {
		position: relative;
	}

	.home-summon-pop,
	.home-mention-pop {
		position: absolute;
		z-index: 40;
		display: flex;
		flex-direction: column;
		gap: 2px;
		width: min(300px, calc(100vw - 32px));
		max-height: min(340px, 50dvh);
		overflow-y: auto;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.home-summon-pop {
		bottom: calc(100% + 8px);
		right: 0;
	}

	.home-summon-head {
		padding: 6px 10px 4px;
		font-size: 12px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.home-mention-pop {
		bottom: calc(100% + 6px);
		left: 0;
	}

	.home-mention-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 7px 9px;
		border: 0;
		border-radius: 9px;
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.home-mention-row:hover {
			background: var(--nv-surface-2);
		}
	}

	.home-mention-row[data-active='true'] {
		background: var(--nv-surface-2);
	}

	.home-mention-name {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
		flex-shrink: 0;
	}

	.home-mention-role {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.foot-icon[data-listening='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.file-row {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.to-chip {
		display: inline-flex;
		align-self: flex-start;
		align-items: center;
		gap: 6px;
		padding: 3px 4px 3px 6px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
	}

	.to-chip button {
		display: inline-flex;
		padding: 2px;
		border: 0;
		border-radius: 999px;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	@media (hover: hover) and (pointer: fine) {
		.to-chip button:hover {
			color: var(--nv-text);
		}
	}

	.upload-hint {
		margin: 0;
		font-size: 12.5px;
		color: var(--nv-danger);
		text-align: center;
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

	@media (hover: hover) and (pointer: fine) {
		.foot-pill-icon:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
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

	@media (hover: hover) and (pointer: fine) {
		.mode-chip:hover {
			color: var(--nv-text);
		}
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

	@media (hover: hover) and (pointer: fine) {
		.foot-icon:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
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

	@media (hover: hover) and (pointer: fine) {
		.starter-chip:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
			transform: translateY(-1px);
		}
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

	@media (hover: hover) and (pointer: fine) {
		.cat-pill:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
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
		.desk-only,
		.apps-menu-wrap,
		.m-theme-btn {
			display: none;
		}

		.m-top-left,
		.m-only-icon,
		.m-inbox-link {
			display: inline-flex;
			align-items: center;
			justify-content: center;
		}

		.home-topbar {
			height: auto;
			min-height: 58px;
			padding: calc(10px + env(safe-area-inset-top, 0px)) 14px 8px;
			gap: 8px;
		}

		.home-topbar[data-has-drawer='true'] {
			display: grid;
			grid-template-columns: 1fr auto 1fr;
			align-items: center;
		}

		.home-topbar[data-has-drawer='true'] .m-top-left {
			justify-self: start;
		}

		.home-topbar[data-has-drawer='true'] .ws-wrap {
			justify-self: center;
			min-width: 0;
			max-width: 100%;
		}

		.home-topbar[data-has-drawer='true'] .top-right {
			justify-self: end;
			gap: 6px;
		}

		.home-topbar[data-has-drawer='true'] .ws-menu {
			left: 50%;
			inset-inline-start: 50%;
			transform: translateX(-50%);
		}

		.ws-trigger {
			min-height: 40px;
			max-width: 152px;
			padding-inline: 12px 10px;
			border-radius: 999px;
			border: 1px solid color-mix(in oklab, var(--nv-border-strong) 78%, transparent);
			background: color-mix(in oklab, var(--nv-surface) 82%, transparent);
			backdrop-filter: blur(14px);
			-webkit-backdrop-filter: blur(14px);
			box-shadow: var(--nv-shadow-sm);
		}

		.ws-label {
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
		}

		.top-search-btn {
			width: 42px;
			height: 42px;
			padding-inline: 0;
			justify-content: center;
			border-radius: 999px;
			border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
			background: color-mix(in oklab, var(--nv-surface) 82%, transparent);
			backdrop-filter: blur(14px);
			-webkit-backdrop-filter: blur(14px);
			color: var(--nv-text);
			box-shadow: var(--nv-shadow-sm);
		}

		.top-search-btn:active {
			transform: scale(0.94);
		}

		.home-stage {
			padding: 14px 14px calc(28px + env(safe-area-inset-bottom, 0px));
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
			overscroll-behavior-x: contain;
			scroll-snap-type: x proximity;
			padding-bottom: 4px;
			scrollbar-width: none;
		}

		.starter-row::-webkit-scrollbar,
		.cat-pills::-webkit-scrollbar {
			display: none;
		}

		.starter-chip {
			flex-shrink: 0;
			scroll-snap-align: start;
		}

		.community-section {
			padding-top: 24px;
			gap: 14px;
		}

		.cat-pills {
			flex-wrap: nowrap;
			overflow-x: auto;
			overscroll-behavior-x: contain;
			scroll-snap-type: x proximity;
			width: 100%;
			scrollbar-width: none;
		}

		.cat-pill {
			flex-shrink: 0;
			scroll-snap-align: start;
		}
	}

	@media (max-width: 359px) {
		.m-glass-circle,
		.top-search-btn {
			width: 38px;
			height: 38px;
		}

		.ws-trigger {
			min-height: 38px;
			max-width: 126px;
			padding-inline: 10px 8px;
			font-size: 13px;
		}
	}
</style>
