<script lang="ts">
	import { onDestroy, onMount, tick, untrack } from 'svelte';
	import { ArrowUpRight, AtSign, Bell, Check, ChevronDown, Equal, Layers, Moon, Search, Settings, Sun, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import { withMention } from '$lib/adapters/chat';
	import FileDropOverlay from '$lib/chat/FileDropOverlay.svelte';
	import { VoiceDictation } from '$lib/chat/voice.svelte';
	import { m } from '$lib/paraglide/messages';
	import PromptComposer, { type ComposerMode } from '$lib/ui/blocks/PromptComposer.svelte';
	import StarterChips, { type StarterChipItem } from '$lib/ui/blocks/StarterChips.svelte';
	import CommunityCard from '$lib/ui/blocks/CommunityCard.svelte';
	import FileChip from '$lib/ui/blocks/FileChip.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import { lengthBucket, track } from '$lib/analytics/track';
	import type { HomeCrewMember, MemberStore } from './memberStore.svelte';

	type Props = {
		store: MemberStore;
		unread?: number;
		onOpenDrawer?: () => void;
	};
	let { store, unread = 0, onOpenDrawer }: Props = $props();

	let draft = $state('');
	let composerMode = $state<ComposerMode>('auto');
	let composerEl = $state<HTMLTextAreaElement>();
	let picker = $state<HTMLInputElement>();
	let toNomi = $state(false);
	let wsOpen = $state(false);
	let appsOpen = $state(false);
	let summonOpen = $state(false);
	let scrolled = $state(false);
	let stackFilter = $state<string>('__all__');
	let dragDepth = $state(0);
	let draggingFiles = $state(false);
	let mention = $state<{ start: number; query: string } | null>(null);
	let mentionActive = $state(0);
	const voice = new VoiceDictation();
	const HIDDEN_CREW = new Set<string>(['personality', 'supervisor']);

	const mentionableCrew = $derived<HomeCrewMember[]>(
		store.crew.filter((member) => !HIDDEN_CREW.has(member.id) || member.isOwn),
	);

	const mentionMatches = $derived(
		mention
			? mentionableCrew.filter((member) => member.name.toLowerCase().startsWith(mention!.query.toLowerCase()))
			: [],
	);

	const activeResume = $derived(store.threads.slice(0, 4));

	const recipient = $derived(
		toNomi || !store.startsWith || store.startsWith === 'nomi'
			? null
			: (store.crew.find((member) => member.id === store.startsWith && !member.isOwn) ?? null),
	);

	type HomeStarter = StarterChipItem & { mode: 'web' | 'chat' | 'presentation' };

	const starters = $derived<HomeStarter[]>([
		{
			label: m.home_starter_pos_label(),
			prompt: m.home_starter_pos_prompt(),
			agent: 'koda' as CrewId,
			mode: 'web',
		},
		{
			label: m.home_starter_bca_label(),
			prompt: m.home_starter_bca_prompt(),
			agent: 'dana' as CrewId,
			mode: 'chat',
		},
		{
			label: m.home_starter_deck_label(),
			prompt: m.home_starter_deck_prompt(),
			agent: 'sora' as CrewId,
			mode: 'presentation',
		},
	]);

	const placeholder = $derived(
		composerMode === 'web'
			? m.home_placeholder_web()
			: composerMode === 'presentation'
				? m.home_placeholder_deck()
				: m.home_placeholder_default(),
	);

	const composerLabels = $derived({
		placeholder,
		ariaLabel: m.home_prompt_label(),
		attach: m.home_attach(),
		attachAria: m.home_attach_aria(),
		modesAria: m.home_modes_aria(),
		app: m.home_mode_app(),
		deck: m.home_mode_deck(),
		chat: m.home_mode_chat(),
		buildApp: m.home_cta_app(),
		createDeck: m.home_cta_deck(),
		askNomi: m.home_cta_chat(),
	});

	const modelLabels = $derived({
		nomiCredits: m.models_nomi_credits(),
		included: m.home_model_included(),
		yourKeys: m.home_model_your_keys(),
		manage: m.home_plan_manage(),
		reasoning: m.home_model_reasoning(),
		empty: m.home_model_empty(),
		menuAria: m.home_model_menu_aria(),
		reasoningAria: m.home_model_reasoning_aria(),
		levels: {
			Low: m.home_model_reasoning_low(),
			Medium: m.home_model_reasoning_medium(),
			High: m.home_model_reasoning_high(),
		},
		hints: {
			Low: m.home_model_hint_low(),
			Medium: m.home_model_hint_medium(),
			High: m.home_model_hint_high(),
		},
	});

	const stackCategories = $derived.by(() => {
		const counts = new Map<string, number>();
		for (const item of store.showcase) {
			const key = item.stack.trim();
			if (key) counts.set(key, (counts.get(key) ?? 0) + 1);
		}
		return [...counts.entries()];
	});

	const visibleShowcase = $derived(
		stackFilter === '__all__'
			? store.showcase
			: store.showcase.filter((item) => item.stack.trim() === stackFilter),
	);

	const hostOf = (url: string) => url.replace(/^https?:\/\//, '').replace(/\/$/, '');

	onMount(() => {
		track('home.view', { theme: store.theme, has_active_threads: store.threads.length > 0 });
		if (window.innerWidth >= 1024 && !store.searchOpen) {
			composerEl?.focus();
		}
	});

	onDestroy(() => {
		voice.stop();
	});

	function findMention() {
		if (!composerEl) return;
		const caret = composerEl.selectionStart ?? draft.length;
		const before = draft.slice(0, caret);
		const match = /(^|\s)@(\w*)$/.exec(before);
		mention = match ? { start: before.length - match[2].length - 1, query: match[2] } : null;
		mentionActive = 0;
	}

	function pickMention(member: HomeCrewMember) {
		if (!mention) return;
		const caret = composerEl?.selectionStart ?? draft.length;
		const inserted = `@${member.name} `;
		draft = draft.slice(0, mention.start) + inserted + draft.slice(caret);
		const at = mention.start + inserted.length;
		mention = null;
		requestAnimationFrame(() => {
			composerEl?.focus();
			composerEl?.setSelectionRange(at, at);
		});
	}

	function summonCrewMember(member: HomeCrewMember) {
		summonOpen = false;
		const tag = `@${member.name} `;
		if (!draft.toLowerCase().includes(`@${member.name.toLowerCase()}`)) {
			draft = draft.trim().length > 0 ? `${tag}${draft}` : tag;
		}
		composerMode = 'chat';
		requestAnimationFrame(() => {
			composerEl?.focus();
			composerEl?.setSelectionRange(draft.length, draft.length);
		});
	}

	function onComposerKeyDown(event: KeyboardEvent) {
		if (mentionMatches.length === 0) return;
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			mentionActive = (mentionActive + 1) % mentionMatches.length;
		} else if (event.key === 'ArrowUp') {
			event.preventDefault();
			mentionActive = (mentionActive - 1 + mentionMatches.length) % mentionMatches.length;
		} else if (event.key === 'Enter' || event.key === 'Tab') {
			event.preventDefault();
			pickMention(mentionMatches[mentionActive]);
		} else if (event.key === 'Escape') {
			event.preventDefault();
			mention = null;
		}
	}

	function toggleVoice() {
		voice.toggle((transcript) => {
			draft = draft.trim() ? `${draft.trimEnd()} ${transcript}` : transcript;
			composerEl?.focus();
		});
	}

	function hasDraggedFiles(event: DragEvent): boolean {
		return Boolean(event.dataTransfer?.types && Array.from(event.dataTransfer.types).includes('Files'));
	}

	function onPageDragEnter(event: DragEvent) {
		if (!hasDraggedFiles(event)) return;
		event.preventDefault();
		dragDepth += 1;
		draggingFiles = true;
	}

	function onPageDragOver(event: DragEvent) {
		if (!hasDraggedFiles(event)) return;
		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = 'copy';
	}

	function onPageDragLeave(event: DragEvent) {
		if (!draggingFiles) return;
		event.preventDefault();
		dragDepth = Math.max(0, dragDepth - 1);
		if (dragDepth === 0) draggingFiles = false;
	}

	function onPageDrop(event: DragEvent) {
		if (!draggingFiles && !hasDraggedFiles(event)) return;
		event.preventDefault();
		dragDepth = 0;
		draggingFiles = false;
		const files = event.dataTransfer?.files;
		if (files?.length) store.uploads.add([...files]);
	}

	$effect(() => {
		if (store.composerFocus === 0) return;
		void tick().then(() => {
			composerEl?.focus();
			composerEl?.setSelectionRange(draft.length, draft.length);
		});
	});

	$effect(() => {
		if (stackFilter !== '__all__' && !stackCategories.some(([name]) => name === stackFilter)) {
			untrack(() => (stackFilter = '__all__'));
		}
	});

	function pickFiles(event: Event & { currentTarget: HTMLInputElement }) {
		const files = event.currentTarget.files;
		if (files?.length) store.uploads.add([...files]);
		event.currentTarget.value = '';
	}

	function pickStarter(item: StarterChipItem) {
		const full = starters.find((entry) => entry.label === item.label);
		const starterIdx = starters.findIndex((entry) => entry.label === item.label);
		const starterKey = starterIdx === 0 ? 'pos_qris' : starterIdx === 1 ? 'bca_recap' : starterIdx === 2 ? 'pitch_deck' : 'starter';
		track('home.starter_click', {
			starter_key: starterKey,
			agent: item.agent,
			mode: full?.mode === 'web' ? 'app' : full?.mode === 'presentation' ? 'deck' : 'chat',
		});
		draft = item.prompt;
		if (full) composerMode = full.mode;
		store.submitError = null;
		composerEl?.focus();
	}

	async function submitPrompt({ text, mode }: { text: string; mode: ComposerMode }) {
		const clean = text.trim();
		if (!clean || store.uploadsBlocked || store.streaming) return;
		const withFiles = store.uploads.uploaded.length > 0;
		const hasMention = /@\w+/.test(clean);
		const looksLikeBuild = !withFiles && !hasMention && /\b(build|bangun|buat|app|aplikasi|website|toko|kasir|landing|portfolio)\b/i.test(clean);
		const trackedMode = mode === 'web' || (mode === 'auto' && looksLikeBuild) ? 'app' : mode === 'presentation' ? 'deck' : 'chat';
		track('home.composer_submit', {
			mode: trackedMode,
			has_files: withFiles,
			file_count: store.uploads.uploaded.length,
			has_mention: Boolean(recipient) || hasMention,
			used_voice: false,
			reasoning: store.selectedThinking.toLowerCase(),
			len_bucket: lengthBucket(clean.length),
		});
		let ok = false;
		if (mode === 'web' || (mode === 'auto' && looksLikeBuild)) {
			ok = await store.startNewApp('web', clean);
		} else if (mode === 'presentation') {
			ok = await store.startNewApp('presentation', clean);
		} else {
			ok = await store.startNewChat(recipient && !hasMention ? withMention(clean, recipient.name) : clean);
		}
		if (ok) {
			draft = '';
			mention = null;
		}
	}

	async function selectWorkspace(id: string) {
		wsOpen = false;
		const chosen = store.workspaces.find((ws) => ws.id === id);
		track('home.workspace_switch', { target_kind: chosen?.meta?.toLowerCase().includes('personal') ? 'personal' : 'team' });
		await store.switchWorkspace(id);
	}
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	class="hm-page"
	data-nv-scroll
	onscroll={(e) => (scrolled = e.currentTarget.scrollTop > 12)}
	ondragenter={onPageDragEnter}
	ondragover={onPageDragOver}
	ondragleave={onPageDragLeave}
	ondrop={onPageDrop}
>
	<FileDropOverlay active={draggingFiles} />
	<div class="hm-wash" data-nv-aura-backdrop aria-hidden="true"></div>

	<header class="hm-topbar" data-scrolled={scrolled}>
		{#if onOpenDrawer}
			<button
				type="button"
				class="hm-mobile-drawer hm-glass-circle"
				aria-label="Open navigation menu"
				onclick={onOpenDrawer}
			>
				<Icon icon={Equal} size={18} />
				{#if unread > 0}
					<span class="hm-unread-dot" aria-label="{unread} unread"></span>
				{/if}
			</button>
		{/if}
		<div class="hm-top-left">
			{#if store.workspaces.length > 0 || store.activeWorkspace}
				<Popover bind:open={wsOpen} align="start" ariaLabel={m.workspace_switcher()}>
					{#snippet trigger()}
						<button
							type="button"
							class="hm-ws-trigger"
							aria-expanded={wsOpen}
							aria-haspopup="dialog"
							aria-busy={store.switchingWorkspace}
							disabled={store.switchingWorkspace}
							onclick={() => {
								wsOpen = !wsOpen;
								appsOpen = false;
							}}
						>
							<span class="hm-ws-dot" data-busy={store.switchingWorkspace} aria-hidden="true"></span>
							<span class="hm-ws-label">
								{store.switchingWorkspace ? m.home_switching_workspace() : store.activeWorkspace}
							</span>
							<Icon icon={ChevronDown} size={13} />
						</button>
					{/snippet}

					{#snippet content()}
						<div class="hm-menu" role="menu" aria-label={m.workspace_switcher()}>
							<span class="hm-pop-head">{m.workspace_switcher()}</span>
							{#each store.workspaces as ws (ws.id)}
								{@const active = ws.id === store.activeWorkspaceId}
								<button
									type="button"
									role="menuitemradio"
									aria-checked={active}
									class="hm-ws-item"
									data-active={active}
									onclick={() => void selectWorkspace(ws.id)}
								>
									<span class="hm-ws-copy">
										<span class="hm-ws-name">{ws.name}</span>
										<span class="hm-ws-meta">{ws.meta}</span>
									</span>
									{#if active}
										<span class="hm-check" aria-hidden="true"><Icon icon={Check} size={13} /></span>
									{/if}
								</button>
							{/each}
							<button
								type="button"
								role="menuitem"
								class="hm-pop-foot"
								onclick={() => {
									wsOpen = false;
									store.openSettings(store.activeWorkspaceId ? `workspaces/${store.activeWorkspaceId}` : 'workspaces');
								}}
							>
								<Icon icon={Settings} size={13} />
								<span>{m.workspace_settings()}</span>
							</button>
						</div>
					{/snippet}
				</Popover>
			{/if}
		</div>

		<div class="hm-top-right">
			{#if onOpenDrawer}
				<a
					href="/inbox"
					class="hm-mobile-inbox hm-glass-circle"
					aria-label={unread > 0 ? `Inbox (${unread} unread)` : 'Inbox'}
				>
					<Icon icon={Bell} size={18} />
					{#if unread > 0}
						<span class="hm-unread-dot" aria-hidden="true"></span>
					{/if}
				</a>
			{/if}
			<button
				type="button"
				class="hm-chip hm-search-btn"
				aria-label={m.search_shortcut()}
				onclick={() => {
					store.searchOpen = true;
					track('home.palette_open', { trigger: 'button' });
				}}
			>
				<span class="hm-mobile-icon"><Icon icon={Search} size={14} /></span>
				<span class="hm-desk-only">{m.search_shortcut()}</span>
				<kbd class="hm-desk-only">⌘K</kbd>
			</button>

			<button
				type="button"
				class="hm-chip hm-theme-btn"
				aria-label={store.theme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
				onclick={() => store.toggleTheme()}
			>
				<Icon icon={store.theme === 'dark' ? Sun : Moon} size={14} />
			</button>

			<Popover bind:open={appsOpen} align="end" ariaLabel={m.home_my_apps()}>
				{#snippet trigger()}
					<button
						type="button"
						class="hm-chip hm-chip-icon"
						aria-expanded={appsOpen}
						aria-haspopup="dialog"
						onclick={() => {
							appsOpen = !appsOpen;
							wsOpen = false;
						}}
					>
						<Icon icon={Layers} size={13} />
						<span class="hm-desk-only">{m.home_my_apps()}</span>
						{#if store.streamLoading && store.apps.length === 0}
							<Skeleton shape="line" width="16px" height="14px" />
						{:else}
							<span class="hm-chip-count">{store.apps.length}</span>
						{/if}
						<Icon icon={ChevronDown} size={12} />
					</button>
				{/snippet}

				{#snippet content()}
					<div class="hm-menu hm-apps-menu" role="menu" aria-label={m.home_my_apps()}>
						<span class="hm-pop-head">{m.home_jump_to_app()}</span>
						{#if store.streamLoading && store.apps.length === 0}
							<div class="hm-apps-skel" role="status" aria-busy="true">
								<Skeleton shape="line" width="70%" height="12px" />
								<Skeleton shape="line" width="54%" height="12px" />
							</div>
						{:else if store.apps.length === 0}
							<p class="hm-menu-empty">{m.home_no_apps_menu()}</p>
						{:else}
							{#each store.apps.slice(0, 6) as app (app.id)}
								<button
									type="button"
									role="menuitem"
									class="hm-app-item"
									onclick={() => {
										appsOpen = false;
										store.openApp(app.id);
									}}
								>
									<Mascot agent={app.agent} size={16} live={false} />
									<span class="hm-app-copy">
										<span class="hm-app-name">{app.name}</span>
										<span class="hm-app-meta">{app.url || app.updated}</span>
									</span>
									<span class="hm-st-dot" data-tone={app.status} aria-hidden="true"></span>
								</button>
							{/each}
						{/if}
						<button
							type="button"
							role="menuitem"
							class="hm-pop-foot hm-pop-foot-spread"
							onclick={() => {
								appsOpen = false;
								store.openAppsList();
							}}
						>
							<span>{m.home_view_all_apps()}</span>
							<Icon icon={ArrowUpRight} size={13} />
						</button>
					</div>
				{/snippet}
			</Popover>
		</div>
	</header>

	<div class="hm-stage">
		{#if store.workspaceError}
			<div class="hm-banner-wrap">
				<StateBanner
					kind="error"
					title={store.workspaceError}
					actionLabel={m.home_retry()}
					onAction={() => (store.workspaceError = null)}
				/>
			</div>
		{/if}

		<section class="hm-hero">
			<div class="hm-mascot">
				<span class="hm-mascot-glow" data-nv-aura-halo aria-hidden="true"></span>
				<Mascot agent="nomi" size={96} live mood={draft.trim() ? 'happy' : 'idle'} />
			</div>
			<h1 class="hm-title">{m.home_greeting({ name: store.person.firstName })}</h1>
			<p class="hm-sub">{m.home_subtitle()}</p>
		</section>

		<section class="hm-composer-wrap">
			<input bind:this={picker} type="file" multiple hidden onchange={pickFiles} />

			<PromptComposer
				bind:value={draft}
				bind:mode={composerMode}
				bind:selectedModel={store.selectedModel}
				bind:selectedThinking={store.selectedThinking}
				bind:textarea={composerEl}
				streaming={store.streaming}
				disabled={store.uploadsBlocked}
				enterSends={store.enterSends}
				clearOnSubmit={false}
				showVoice={true}
				voiceState={voice.listening ? 'listening' : 'idle'}
				models={store.models}
				modelsLoading={store.streamLoading && store.models.length === 0}
				labels={composerLabels}
				{modelLabels}
				onattach={() => picker?.click()}
				onvoice={toggleVoice}
				oninput={findMention}
				onkeydown={onComposerKeyDown}
				onManageKeys={() => store.openSettings('models')}
				onsubmit={(payload) => void submitPrompt(payload)}
			>
				{#snippet actions()}
					{#if mentionableCrew.length > 0}
						<Popover bind:open={summonOpen} align="end" ariaLabel="Mention crew">
							{#snippet trigger()}
								<button
									type="button"
									class="hm-mention-trigger"
									aria-label="Mention crew"
									aria-expanded={summonOpen}
									aria-haspopup="menu"
									onclick={() => (summonOpen = !summonOpen)}
								>
									<Icon icon={AtSign} size={14} />
								</button>
							{/snippet}
							{#snippet content()}
								<div class="hm-menu hm-crew-menu" role="menu" aria-label="Mention crew">
									<span class="hm-pop-head">Mention crew</span>
									{#each mentionableCrew as member (member.name)}
										<button
											type="button"
											role="menuitem"
											class="hm-crew-opt"
											onclick={() => summonCrewMember(member)}
										>
											<Mascot
												agent={member.id}
												shape={member.shape}
												tone={member.tone}
												size={20}
												live
												mood={member.status === 'working' ? 'thinking' : 'idle'}
											/>
											<span class="hm-crew-copy">
												<span class="hm-crew-name">{member.name}</span>
												<span class="hm-crew-role">{member.role}</span>
											</span>
										</button>
									{/each}
								</div>
							{/snippet}
						</Popover>
					{/if}
				{/snippet}
				{#snippet header()}
					{#if store.uploads.chips.length > 0}
						<div class="hm-file-row">
							{#each store.uploads.chips as chip (chip.key)}
								<FileChip
									name={chip.name}
									status={chip.status}
									detail={store.fileDetail(chip)}
									progress={chip.progress}
									removeLabel={m.files_remove()}
									retryLabel={m.files_retry()}
									onremove={() => store.uploads.remove(chip.key)}
									onretry={() => store.uploads.retry(chip.key)}
								/>
							{/each}
						</div>
					{/if}
					{#if recipient}
						<span class="hm-to-chip">
							<Mascot agent={recipient.id} size={16} live={false} />
							<span>{m.home_to_member({ name: recipient.name })}</span>
							<button
								type="button"
								aria-label={m.home_to_nomi_instead()}
								title={m.home_to_nomi_instead()}
								onclick={() => (toNomi = true)}
							>
								<Icon icon={X} size={12} />
							</button>
						</span>
					{/if}
				{/snippet}
			</PromptComposer>

			{#if store.submitError}
				<div class="hm-error-box">
					<StateBanner
						kind={store.submitError.kind}
						title={store.submitError.title}
						detail={store.submitError.detail}
						actionLabel={draft.trim() ? m.home_retry() : undefined}
						onAction={() => void submitPrompt({ text: draft, mode: composerMode })}
					/>
				</div>
			{/if}

			{#if store.uploadHint}
				<p class="hm-upload-hint" role="status">{store.uploadHint}</p>
			{/if}
			<span class="sr-only" aria-live="polite">{store.uploadNote}</span>

			<div class="hm-starters">
				<StarterChips items={starters} ariaLabel={m.home_starters_aria()} onpick={pickStarter} />
			</div>

			{#if mentionMatches.length > 0}
				<div class="hm-mention-list" role="listbox" aria-label="Crew mentions">
					{#each mentionMatches as member, idx (member.name)}
						<button
							type="button"
							role="option"
							aria-selected={idx === mentionActive}
							class="hm-crew-opt"
							data-active={idx === mentionActive ? 'true' : undefined}
							onmousedown={(event) => {
								event.preventDefault();
								pickMention(member);
							}}
						>
							<Mascot
								agent={member.id}
								shape={member.shape}
								tone={member.tone}
								size={20}
								live
								mood={member.status === 'working' ? 'thinking' : 'idle'}
							/>
							<span class="hm-crew-copy">
								<span class="hm-crew-name">{member.name}</span>
								<span class="hm-crew-role">{member.role}</span>
							</span>
						</button>
					{/each}
				</div>
			{/if}
		</section>

		{#if activeResume.length > 0}
			<section class="hm-continue" aria-label="Continue">
				<div class="hm-cont-head">
					<span class="hm-cont-label">Continue</span>
					<a href="/chats" class="hm-cont-all">All crew</a>
				</div>
				<div class="hm-cont-strip">
					{#each activeResume as thread (thread.id)}
						<a href={thread.href} class="hm-cont-pill">
							{#if thread.members && thread.members.length > 1}
								<span class="hm-cont-stack" aria-hidden="true">
									{#each thread.members.slice(0, 3) as memberId, idx (`${memberId}-${idx}`)}
										<span class="hm-cont-stack-item">
											<Mascot agent={memberId} size={16} live mood={thread.working ? 'thinking' : 'idle'} />
										</span>
									{/each}
								</span>
							{:else}
								<Mascot agent={thread.agent} size={20} live mood={thread.working ? 'thinking' : 'idle'} />
							{/if}
							<span class="hm-cont-title">{thread.title}</span>
							{#if thread.working}
								<span class="hm-cont-dot" aria-label="Working"></span>
							{/if}
						</a>
					{/each}
				</div>
			</section>
		{/if}

		<section class="hm-community" aria-labelledby="hm-comm-heading">
			<div class="hm-comm-head">
				<h2 id="hm-comm-heading">{m.home_community_heading()}</h2>
				{#if stackCategories.length > 1}
					<div class="hm-cat-pills" role="tablist" aria-label={m.home_community_heading()}>
						<button
							type="button"
							role="tab"
							aria-selected={stackFilter === '__all__'}
							class="hm-cat-pill"
							data-active={stackFilter === '__all__'}
							onclick={() => (stackFilter = '__all__')}
						>
							<span>{m.home_community_all()}</span>
							<span class="hm-cat-num">{store.showcase.length}</span>
						</button>
						{#each stackCategories as [stack, count] (stack)}
							<button
								type="button"
								role="tab"
								aria-selected={stackFilter === stack}
								class="hm-cat-pill"
								data-active={stackFilter === stack}
								onclick={() => {
								stackFilter = stack;
								track('home.community_click', { stack, action: 'filter' });
							}}
							>
								<span>{stack}</span>
								<span class="hm-cat-num">{count}</span>
							</button>
						{/each}
					</div>
				{/if}
			</div>

			{#if store.remixError}
				<StateBanner kind="error" title={m.home_remix_failed()} detail={store.remixError} />
			{/if}

			{#if store.streamLoading && store.showcase.length === 0 && !store.showcaseFailed}
				<div class="hm-comm-grid" role="status" aria-busy="true" aria-label={m.app_loading()}>
					{#each [0, 1, 2] as idx (idx)}
						<div class="hm-comm-skel">
							<Skeleton shape="card" height="148px" />
							<Skeleton shape="line" width="64%" height="14px" />
							<Skeleton shape="line" width="42%" height="12px" />
						</div>
					{/each}
				</div>
			{:else if store.showcaseFailed}
				<StateBanner
					kind="error"
					title={m.home_community_error_title()}
					detail={m.home_community_error_body()}
					actionLabel={m.home_retry()}
					onAction={() => void store.retryHomeData()}
				/>
			{:else if visibleShowcase.length === 0}
				<StateBanner
					kind="empty"
					title={m.home_community_empty_title()}
					detail={m.home_community_empty_body()}
				/>
			{:else}
				<div class="hm-comm-grid">
					{#each visibleShowcase.slice(0, 6) as item (item.id)}
						<CommunityCard
							name={item.name}
							author={item.team || m.home_community_maker_fallback()}
							category={item.stack}
							blurb={item.blurb}
							host={hostOf(item.url)}
							busy={store.remixingId === item.id}
							actionLabel={m.home_community_remix_label({ name: item.name })}
							onclick={() => {
								track('home.community_click', { stack: item.stack, action: 'remix' });
								void store.remixShowcase(item.id);
							}}
						/>
					{/each}
				</div>
			{/if}
		</section>
	</div>
</div>

<style>
	.hm-page {
		position: relative;
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		scroll-padding-block-start: var(--nv-topbar-h);
	}

	.hm-wash {
		position: absolute;
		inset-inline: 0;
		top: 0;
		height: 460px;
		z-index: 0;
		opacity: var(--nv-aura-wash-opacity);
		pointer-events: none;
		mask-image: linear-gradient(to bottom, black 0%, black 42%, transparent 100%);
	}

	.hm-topbar {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding-inline: 18px 20px;
		background: transparent;
		pointer-events: none;
	}

	.hm-top-left,
	.hm-top-right {
		display: flex;
		align-items: center;
		gap: 8px;
		pointer-events: auto;
	}

	.hm-glass-circle {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 42px;
		height: 42px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 82%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		text-decoration: none;
		cursor: pointer;
		flex-shrink: 0;
		pointer-events: auto;
		box-shadow: var(--nv-shadow-sm);
		-webkit-tap-highlight-color: transparent;
		touch-action: manipulation;
	}

	.hm-mobile-drawer,
	.hm-mobile-inbox {
		display: none;
	}

	.hm-unread-dot {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--nv-accent);
		box-shadow: 0 0 0 2px var(--nv-surface);
	}

	.hm-ws-trigger {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 30px;
		max-width: 220px;
		padding-inline: 10px 8px;
		border-radius: 9px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 600;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.hm-topbar[data-scrolled='true'] .hm-ws-trigger {
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		box-shadow: var(--nv-panel-shadow);
		backdrop-filter: blur(10px);
	}

	@media (hover: hover) {
		.hm-ws-trigger:hover:not(:disabled) {
			background: var(--nv-surface);
			box-shadow: var(--nv-panel-shadow);
		}
	}

	.hm-ws-trigger:disabled {
		opacity: 0.72;
		cursor: progress;
	}

	.hm-ws-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.hm-ws-dot[data-busy='true'] {
		opacity: 0.5;
	}

	.hm-ws-label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		letter-spacing: -0.01em;
	}

	.hm-menu {
		display: flex;
		width: 244px;
		max-width: 100%;
		flex-direction: column;
		gap: 3px;
	}

	.hm-apps-menu {
		width: 272px;
	}

	.hm-pop-head {
		padding: 4px 9px 5px;
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.hm-ws-item,
	.hm-app-item,
	.hm-pop-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		width: 100%;
		min-height: 36px;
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
		.hm-ws-item:hover,
		.hm-app-item:hover,
		.hm-pop-foot:hover {
			background: var(--nv-surface-hover);
		}
	}

	.hm-ws-item[data-active='true'] {
		background: var(--nv-surface-2);
	}

	.hm-ws-copy,
	.hm-app-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.hm-ws-name,
	.hm-app-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 600;
	}

	.hm-ws-meta,
	.hm-app-meta {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.hm-check {
		display: inline-flex;
		color: var(--nv-accent-text);
		flex-shrink: 0;
	}

	.hm-pop-foot {
		justify-content: flex-start;
		margin-top: 3px;
		padding-top: 9px;
		border-top: 1px solid var(--nv-border);
		border-radius: 0 0 8px 8px;
		color: var(--nv-text-2);
	}

	.hm-pop-foot-spread {
		justify-content: space-between;
	}

	.hm-apps-skel {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 8px 9px;
	}

	.hm-menu-empty {
		margin: 0;
		padding: 10px 9px;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.hm-st-dot {
		width: 7px;
		height: 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text-3);
		flex-shrink: 0;
	}

	.hm-st-dot[data-tone='live'] {
		background: var(--nv-accent);
	}

	.hm-st-dot[data-tone='building'] {
		background: var(--nv-warn);
	}

	.hm-chip {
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
		transition: color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.hm-chip:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.hm-chip-icon {
		padding-inline: 9px 10px;
	}

	.hm-chip kbd {
		padding: 1px 5px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-family: inherit;
		font-size: 10.5px;
	}

	.hm-chip-count {
		padding: 1px 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.hm-theme-btn {
		display: none;
		padding-inline: 8px;
	}

	.hm-mobile-icon {
		display: none;
	}

	.hm-stage {
		position: relative;
		z-index: 1;
		display: flex;
		width: 100%;
		max-width: 960px;
		margin-inline: auto;
		flex-direction: column;
		align-items: center;
		gap: 28px;
		padding: 28px 24px 64px;
	}

	.hm-banner-wrap {
		width: 100%;
		max-width: 720px;
	}

	.hm-hero {
		display: flex;
		flex-direction: column;
		align-items: center;
		text-align: center;
		gap: 10px;
	}

	.hm-mascot {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 104px;
		height: 104px;
		margin-bottom: 4px;
	}

	.hm-mascot-glow {
		position: absolute;
		inset: -14px;
		border-radius: var(--nv-r-pill);
		opacity: 0.6;
		z-index: -1;
	}

	.hm-title {
		margin: 0;
		font-size: clamp(24px, 3.2vw, 32px);
		font-weight: 600;
		letter-spacing: -0.025em;
		line-height: 1.15;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.hm-sub {
		margin: 0;
		max-width: 50ch;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.hm-composer-wrap {
		display: flex;
		width: 100%;
		max-width: 720px;
		flex-direction: column;
		gap: 12px;
	}

	.hm-file-row {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.hm-to-chip {
		display: inline-flex;
		align-self: flex-start;
		align-items: center;
		gap: 6px;
		padding: 4px 8px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
	}

	.hm-to-chip button {
		display: inline-flex;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.hm-error-box {
		width: 100%;
	}

	.hm-upload-hint {
		margin: 0;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.hm-starters {
		width: 100%;
		padding-top: 2px;
	}

	.hm-mention-trigger {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: var(--nv-r-sm);
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.hm-mention-trigger:active {
		transform: scale(0.95);
	}

	@media (hover: hover) and (pointer: fine) {
		.hm-mention-trigger:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.hm-crew-menu {
		width: 260px;
		max-height: 280px;
		overflow-y: auto;
	}

	.hm-mention-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
		width: 100%;
		max-height: 240px;
		overflow-y: auto;
		padding: 6px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.hm-crew-opt {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		min-height: 40px;
		padding: 6px 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.hm-crew-opt[data-active='true'],
	.hm-crew-opt:active {
		background: var(--nv-surface-2);
	}

	@media (hover: hover) and (pointer: fine) {
		.hm-crew-opt:hover {
			background: var(--nv-surface-2);
		}
	}

	.hm-crew-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.hm-crew-name {
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.hm-crew-role {
		font-size: 11.5px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.hm-continue {
		display: none;
		width: 100%;
		max-width: 720px;
		flex-direction: column;
		gap: 8px;
	}

	.hm-cont-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-inline: 2px;
	}

	.hm-cont-label {
		font-size: 11.5px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.hm-cont-all {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.hm-cont-strip {
		display: flex;
		gap: 8px;
		overflow-x: auto;
		scrollbar-width: none;
		padding-bottom: 2px;
		scroll-snap-type: x proximity;
	}

	.hm-cont-strip::-webkit-scrollbar {
		display: none;
	}

	.hm-cont-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 40px;
		max-width: 220px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 500;
		text-decoration: none;
		flex-shrink: 0;
		scroll-snap-align: start;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.hm-cont-pill:active {
		background: var(--nv-surface-2);
		transform: scale(0.97);
	}

	.hm-cont-stack {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
	}

	.hm-cont-stack-item {
		display: inline-flex;
	}

	.hm-cont-stack-item + .hm-cont-stack-item {
		margin-left: -6px;
	}

	.hm-cont-title {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.hm-cont-dot {
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.hm-community {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 14px;
		margin-top: 12px;
	}

	.hm-comm-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.hm-comm-head h2 {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.hm-cat-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.hm-cat-pill {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 28px;
		padding-inline: 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.hm-cat-pill[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 600;
	}

	.hm-cat-num {
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.hm-comm-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
		width: 100%;
	}

	.hm-comm-skel {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	@media (max-width: 960px) {
		.hm-continue {
			display: flex;
		}

		.hm-comm-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@media (max-width: 768px) {
		.hm-topbar {
			display: grid;
			grid-template-columns: minmax(42px, 1fr) minmax(0, auto) minmax(42px, 1fr);
			align-items: center;
			height: auto;
			padding: calc(10px + env(safe-area-inset-top, 0px)) 14px 10px;
			background: linear-gradient(
				to bottom,
				var(--nv-bg) 55%,
				color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
			);
		}

		.hm-mobile-drawer {
			display: inline-flex;
			justify-self: start;
		}

		.hm-top-left {
			justify-self: center;
		}

		.hm-top-right {
			justify-self: end;
		}

		.hm-ws-trigger {
			height: 40px;
			padding-inline: 14px 12px;
			border-radius: 999px;
			border: 1px solid color-mix(in oklab, var(--nv-border-strong) 82%, transparent);
			background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
			backdrop-filter: blur(14px);
			-webkit-backdrop-filter: blur(14px);
			box-shadow: var(--nv-shadow-sm);
		}

		.hm-mobile-inbox {
			display: inline-flex;
		}

		.hm-desk-only {
			display: none;
		}

		.hm-mobile-icon {
			display: inline-flex;
		}

		.hm-theme-btn,
		.hm-chip-icon {
			display: none;
		}

		.hm-search-btn {
			width: 42px;
			height: 42px;
			padding: 0;
			border-radius: 999px;
			justify-content: center;
			border: 1px solid color-mix(in oklab, var(--nv-border-strong) 82%, transparent);
			background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
			backdrop-filter: blur(14px);
			-webkit-backdrop-filter: blur(14px);
			box-shadow: var(--nv-shadow-sm);
		}

		.hm-stage {
			gap: 22px;
			padding: 16px 14px calc(32px + env(safe-area-inset-bottom, 0px));
		}

		.hm-ws-item,
		.hm-app-item,
		.hm-pop-foot {
			min-height: 44px;
		}

		.hm-menu,
		.hm-apps-menu {
			width: 100%;
		}

		.hm-mention-trigger {
			width: 40px;
			height: 40px;
		}
	}

	@media (max-width: 440px) {
		.hm-comm-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
