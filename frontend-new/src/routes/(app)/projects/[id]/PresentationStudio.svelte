<script lang="ts">
	import '$lib/ui/tokens.css';
	import { tick, untrack } from 'svelte';
	import {
		Check,
		ChevronLeft,
		ChevronRight,
		Download,
		FileText,
		Play,
		Presentation,
		RotateCw,
	} from '@lucide/svelte';
	import { invalidate } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getThemeContext, setThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/toasts';
	import ChatView from '$lib/chat/ChatView.svelte';
	import type { ChatEvent } from '$lib/chat/events';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import TopBar from '$lib/ui/shells/TopBar.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import ProgressBlock from '$lib/ui/blocks/ProgressBlock.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { slideSrc } from '$lib/design/deck';
	import { exportVersion, fileSize, saveFile, type ExportFormat } from '$lib/design/studioExport';
	import { approveVersion } from '$lib/design/studioApprove';
	import { phoneView } from '$lib/phone.svelte';
	import type { PageData } from './$types';

	type DeckExportFormat = Extract<ExportFormat, 'pdf' | 'pptx'>;

	type ExportJob = {
		format: DeckExportFormat;
		status: 'running' | 'done' | 'failed';
		progress: number;
		detail: string;
		file?: { blob: Blob; name: string; size: number };
		error?: string;
	};

	type Props = {
		data: Extract<PageData, { kind: 'presentation' }>;
		loading?: boolean;
		error?: string | null;
		onretry?: () => void;
		themeOverride?: 'dark' | 'light' | 'system';
		fetcher?: typeof fetch;
	};

	let {
		data,
		loading = false,
		error = null,
		onretry,
		themeOverride,
		fetcher,
	}: Props = $props();

	const themeCtx = getThemeContext();
	const theme = $derived(themeOverride ?? themeCtx?.theme ?? data.theme ?? 'system');
	setThemeContext({
		get theme() {
			return theme;
		},
		changeTheme: (next) => themeCtx?.changeTheme(next),
	});

	const phone = phoneView(untrack(() => Boolean(data.phone)));
	let desktop = $state(untrack(() => !Boolean(data.phone)));

	$effect(() => {
		if (typeof window === 'undefined') return;
		const mq = window.matchMedia('(min-width: 1024px)');
		const sync = () => {
			desktop = mq.matches;
		};
		sync();
		mq.addEventListener('change', sync);
		return () => mq.removeEventListener('change', sync);
	});

	const deck = $derived(data.studio.deck);
	const slides = $derived(data.studio.slides);
	let current = $state(0);
	let stage = $state<HTMLIFrameElement>();
	let strip = $state<HTMLElement>();
	let stageLoaded = $state(false);
	let stageFailed = $state(false);
	let stageReloadKey = $state(0);
	let asking = $state(false);
	let tabletChatOpen = $state(false);
	let exportOpen = $state(false);
	let soraWorking = $state(false);
	let chatStarted = $state(false);
	let approveError = $state('');
	let exportJob = $state<ExportJob | null>(null);
	let approved = $state<number | null>(null);
	let approving = $state(false);
	let toastSeq = 0;
	let toastItems = $state<ToastEntry[]>([]);

	$effect(() => {
		if (slides.length > 0 && current >= slides.length) {
			current = slides.length - 1;
		}
	});

	$effect(() => {
		void deck?.preview_token;
		void stageReloadKey;
		stageLoaded = false;
		stageFailed = false;
		const timer = setTimeout(() => {
			stageLoaded = true;
		}, 900);
		return () => clearTimeout(timer);
	});

	const approvedVersion = $derived(approved ?? data.studio.approval?.version ?? null);
	const isApproved = $derived(Boolean(deck && approvedVersion === deck.version));
	const hasDeck = $derived(Boolean(deck && slides.length > 0));
	const isLoading = $derived(loading);
	const showSoraIdle = $derived(data.messages.length === 0 && !chatStarted && !soraWorking);
	const projectName = $derived(cleanMiddot(data.project.name));
	const soraMood = $derived<'thinking' | 'happy' | 'idle'>(
		soraWorking || isLoading ? 'thinking' : isApproved ? 'happy' : 'idle',
	);
	const sub = $derived(
		deck
			? cleanMiddot(m.studio_deck_sub({ count: String(slides.length), version: String(deck.version) }))
			: cleanMiddot(m.studio_deck_making()),
	);
	const presentHref = $derived(
		deck ? `/design-preview/${encodeURIComponent(deck.preview_token)}/index.html#/${current + 1}` : '',
	);
	const activeSlideLabel = $derived(
		cleanMiddot(
			m.studio_slide_label({
				number: String(current + 1),
				title: cleanMiddot(slides[current]?.title || m.studio_slide_untitled()),
			}),
		),
	);

	function cleanMiddot(raw: string): string {
		return raw.replace(/\u00c2\u00b7/g, '·');
	}

	function formatExportSize(bytes: number): string {
		if (!Number.isFinite(bytes) || bytes <= 0) return '';
		if (bytes < 1024 * 1024 * 1024) return fileSize(bytes);
		return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)}\u00a0GB`;
	}

	function plainError(raw: string | null | undefined, fallback: string): string {
		if (!raw) return fallback;
		const trimmed = cleanMiddot(raw.trim());
		if (!trimmed) return fallback;
		if (
			/\b[45]\d{2}\b|\bERR_[A-Z0-9_]+\b|\b[a-z0-9]+_[a-z0-9_]+\b|·\s*[a-z_]+|status\s*\d{3}|ECONNREFUSED|EAI_AGAIN|ENOTFOUND|ETIMEDOUT|stack\s*trace|HTTP\s*\d{3}|chromium|ffmpeg|playwright|puppeteer|exception|traceback/i.test(
				trimmed,
			)
		) {
			return fallback;
		}
		return trimmed;
	}

	const safeStageError = $derived(
		error
			? plainError(error, m.error_title())
			: stageFailed
				? m.studio_pen_failed_title()
				: '',
	);

	function pushLocalToast(title: string, tone: ToastEntry['tone'] = 'ok', detail?: string) {
		const id = ++toastSeq;
		toastItems = [...toastItems.slice(-2), { id, title, detail, tone }];
		setTimeout(() => {
			toastItems = toastItems.filter((item) => item.id !== id);
		}, 4200);
	}

	function show(index: number) {
		if (!slides.length) return;
		current = Math.max(0, Math.min(index, slides.length - 1));
		stage?.contentWindow?.postMessage({ type: 'preview-goto', idx: current }, '*');
		const picked = current;
		void tick().then(() => {
			strip?.querySelector(`[data-slide="${picked}"]`)?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
		});
	}

	function handleStageLoad() {
		stageLoaded = true;
		stageFailed = false;
		show(current);
	}

	function handleStageError() {
		stageLoaded = true;
		stageFailed = true;
	}

	function reloadStage() {
		stageFailed = false;
		stageReloadKey += 1;
		onretry?.();
	}

	let swipeFrom: number | null = null;

	function onpointerup(event: PointerEvent) {
		if (swipeFrom === null) return;
		const moved = event.clientX - swipeFrom;
		swipeFrom = null;
		if (Math.abs(moved) > 40) show(current + (moved < 0 ? 1 : -1));
	}

	function isTypingTarget(target: EventTarget | null): boolean {
		const el = target as HTMLElement | null;
		if (!el) return false;
		const tag = el.tagName;
		return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || el.isContentEditable;
	}

	function onkeydown(event: KeyboardEvent) {
		if (!hasDeck || slides.length < 2 || exportOpen || tabletChatOpen || asking) return;
		if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) return;
		if (isTypingTarget(event.target)) return;
		if (event.key === 'ArrowRight') {
			event.preventDefault();
			show(current + 1);
		} else if (event.key === 'ArrowLeft') {
			event.preventDefault();
			show(current - 1);
		}
	}

	async function approve() {
		if (!deck || approving) return;
		approving = true;
		approveError = '';
		const kept = await approveVersion(data.project.session_id, deck.version, fetcher ?? fetch);
		approving = false;
		if (kept) {
			approved = deck.version;
			pushLocalToast(m.studio_approved_version({ version: String(deck.version) }), 'ok');
		} else {
			approveError = m.studio_approve_failed();
		}
	}

	function exportKindLabel(format: DeckExportFormat): string {
		return format === 'pdf' ? m.studio_export_kind_pdf() : m.studio_export_kind_pptx();
	}

	function openExport() {
		exportOpen = true;
	}

	async function runExport(format: DeckExportFormat) {
		if (!deck) return;
		const version = deck.version;
		const kind = exportKindLabel(format);
		exportJob = {
			format,
			status: 'running',
			progress: 0.24,
			detail: m.studio_export_making_detail({ version: String(version) }),
		};

		const timer = setInterval(() => {
			if (exportJob && exportJob.status === 'running' && exportJob.progress < 0.86) {
				exportJob = { ...exportJob, progress: Math.min(0.86, exportJob.progress + 0.14) };
			}
		}, 450);

		const made = await exportVersion(data.project.session_id, version, format, fetcher ?? fetch);
		clearInterval(timer);

		if (made.ok) {
			const sizeLabel = formatExportSize(made.size);
			const summary = sizeLabel ? `${cleanMiddot(made.name)} · ${sizeLabel}` : cleanMiddot(made.name);
			exportJob = {
				format,
				status: 'done',
				progress: 1,
				detail: summary,
				file: { blob: made.blob, name: made.name, size: made.size },
			};
			if (exportOpen) {
				saveFile(made.blob, made.name);
			} else {
				toasts.show({
					kind: 'success',
					title: m.studio_export_ready({ kind }),
					detail: summary,
					action: { label: m.studio_export_download(), onclick: () => saveFile(made.blob, made.name) },
					duration: 5 * 60_000,
				});
			}
			return;
		}

		const safeDetail = plainError(made.reason, m.studio_export_nothing_charged());
		const combinedDetail =
			safeDetail === m.studio_export_nothing_charged()
				? safeDetail
				: `${safeDetail} · ${m.studio_export_nothing_charged()}`;
		exportJob = {
			format,
			status: 'failed',
			progress: 0,
			detail: combinedDetail,
			error: combinedDetail,
		};
		if (!exportOpen) {
			toasts.show({
				kind: 'error',
				title: m.studio_export_failed({ kind }),
				detail: combinedDetail,
				action: { label: m.studio_export_try_again(), onclick: () => void runExport(format) },
			});
		}
	}

	function handleChatEvent(event: ChatEvent) {
		if (
			event.kind === 'MessageCreated' ||
			event.kind === 'AgentSessionStarted' ||
			event.kind === 'AgentPhaseChanged' ||
			event.kind === 'TurnCompleted'
		) {
			chatStarted = true;
		}
		if (event.kind === 'AgentSessionStarted' || event.kind === 'AgentPhaseChanged') {
			soraWorking = true;
		} else if (
			event.kind === 'DesignChanged' ||
			event.kind === 'TurnCompleted' ||
			event.kind === 'TurnFailed' ||
			event.kind === 'ChatSettled' ||
			event.kind === 'AgentSessionEnded'
		) {
			soraWorking = false;
			if (event.kind === 'DesignChanged' || event.kind === 'TurnCompleted' || event.kind === 'ChatSettled') {
				void invalidate('app:workspace-project');
			}
		}
	}
</script>

<svelte:head><title>{projectName} · {m.app_name()}</title></svelte:head>
<svelte:window {onkeydown} />

{#snippet soraIdlePrompt()}
	{#if showSoraIdle}
		<div class="ps-sora-idle" data-testid="sora-idle-prompt">
			<Mascot agent="sora" size={32} live mood="idle" />
			<p class="ps-sora-idle-title">Ask Sora to refine this deck</p>
			<p class="ps-sora-idle-body">
				Reorder slides, tighten headlines, update speaker notes, or switch the tone.
			</p>
		</div>
	{/if}
{/snippet}

<div class="ps-root" data-nv-root data-theme={theme}>
	{#if phone.current && asking}
		<div class="ps-mobile-shell">
			<div class="ps-topbar-wrap">
				<TopBar>
					{#snippet leading()}
						<button
							type="button"
							class="ps-m-back-btn"
							aria-label={m.mobile_back()}
							onclick={() => (asking = false)}
						>
							<Icon icon={ChevronLeft} size={20} />
						</button>
						<div class="ps-head-copy">
							<h1 class="ps-h1">{projectName}</h1>
							<span class="ps-sora-inline">
								<Mascot agent="sora" size={20} live mood={soraMood} />
								<span>{m.studio_sora_panel()}</span>
							</span>
						</div>
					{/snippet}
				</TopBar>
			</div>
			<div class="ps-chat-body">
				<ChatView
					{data}
					pane
					placeholder={m.studio_message_sora()}
					onevent={handleChatEvent}
					after={soraIdlePrompt}
				/>
			</div>
		</div>
	{:else if phone.current}
		<section aria-label={m.studio_presentation()} class="ps-mobile-shell">
			<div class="ps-topbar-wrap">
				<TopBar>
					{#snippet leading()}
						<a href="/projects" class="ps-back-link">
							<Icon icon={ChevronLeft} size={18} />
							<span>{m.nav_projects()}</span>
						</a>
					{/snippet}
					{#snippet trailing()}
						{#if exportJob?.status === 'running'}
							<Badge tone="warn" dot>{m.studio_export()}</Badge>
						{/if}
					{/snippet}
				</TopBar>
			</div>

			<div class="ps-m-header">
				<h1 class="ps-m-title">{projectName}</h1>
				<p class="ps-m-sub">{sub}</p>
			</div>

			{#if isLoading}
				<div class="ps-m-scroll" data-nv-scroll>
					<div class="ps-m-loading" data-testid="deck-loading" aria-busy="true" role="status">
						<div class="ps-skel-stage">
							<Skeleton shape="card" width="100%" height="100%" />
						</div>
						<div class="ps-loading-meta">
							<Mascot agent="sora" size={32} live mood="thinking" />
							<span class="ps-loading-copy">{m.studio_deck_making()}</span>
						</div>
						<Skeleton shape="line" width="52%" height="14px" />
						<Skeleton shape="line" width="88%" height="14px" />
					</div>
				</div>
			{:else if safeStageError}
				<div class="ps-m-scroll" data-nv-scroll>
					{#if approveError}
						<div class="ps-m-alert">
							<StateBanner
								kind="error"
								title={approveError}
								actionLabel={m.studio_export_try_again()}
								onAction={() => void approve()}
							/>
						</div>
					{/if}
					<div class="ps-m-alert">
						<StateBanner
							kind="error"
							title={safeStageError}
							detail={m.studio_export_nothing_charged()}
							actionLabel={m.studio_export_try_again()}
							onAction={reloadStage}
						/>
					</div>
				</div>
			{:else if hasDeck && deck}
				<div class="ps-m-scroll" data-nv-scroll>
					{#if approveError}
						<div class="ps-m-alert">
							<StateBanner
								kind="error"
								title={approveError}
								actionLabel={m.studio_export_try_again()}
								onAction={() => void approve()}
							/>
						</div>
					{/if}
					<div class="ps-m-stage-pad">
						<div class="ps-m-stage">
							{#key stageReloadKey}
								<iframe
									bind:this={stage}
									title={activeSlideLabel}
									sandbox="allow-scripts"
									src={slideSrc(deck.preview_token, 0)}
									onload={handleStageLoad}
									onerror={handleStageError}
									class="ps-m-iframe"
								></iframe>
							{/key}
							{#if !stageLoaded}
								<div class="ps-stage-skel" aria-hidden="true">
									<Skeleton shape="card" width="100%" height="100%" />
								</div>
							{/if}
							<div
								aria-hidden="true"
								data-part="swipe"
								class="ps-swipe"
								onpointerdown={(event) => (swipeFrom = event.clientX)}
								{onpointerup}
								onpointercancel={() => (swipeFrom = null)}
							></div>
						</div>
					</div>

					<div class="ps-m-nav">
						<Button
							variant="ghost"
							size="lg"
							iconOnly
							ariaLabel={m.studio_slide_previous()}
							disabled={current <= 0}
							onclick={() => show(current - 1)}
						>
							<Icon icon={ChevronLeft} size={18} />
						</Button>
						<span class="ps-counter">{current + 1} / {slides.length}</span>
						<Button
							variant="ghost"
							size="lg"
							iconOnly
							ariaLabel={m.studio_slide_next()}
							disabled={current >= slides.length - 1}
							onclick={() => show(current + 1)}
						>
							<Icon icon={ChevronRight} size={18} />
						</Button>
					</div>

					<nav bind:this={strip} aria-label={m.studio_slides()} class="ps-m-strip" data-nv-scroll>
						{#each slides as item, index (index)}
							<button
								type="button"
								data-slide={index}
								aria-current={index === current ? 'true' : undefined}
								aria-label={cleanMiddot(
									m.studio_slide_label({
										number: String(index + 1),
										title: cleanMiddot(item.title || m.studio_slide_untitled()),
									}),
								)}
								class="ps-thumb"
								data-active={index === current ? 'true' : undefined}
								onclick={() => show(index)}
							>
								<span class="ps-thumb-num">{index + 1}</span>
								<span class="ps-thumb-box">
									<iframe
										title=""
										tabindex="-1"
										loading="lazy"
										sandbox="allow-scripts"
										src={slideSrc(deck.preview_token, index)}
										class="ps-thumb-frame"
									></iframe>
								</span>
							</button>
						{/each}
					</nav>

					<div class="ps-m-notes-pad">
						<section aria-label={m.studio_notes()} class="ps-notes-card">
							<h2 class="ps-notes-label">{m.studio_notes()}</h2>
							<p class="ps-notes-body" data-empty={!slides[current]?.notes ? 'true' : undefined}>
								{cleanMiddot(slides[current]?.notes || m.studio_notes_none())}
							</p>
						</section>
					</div>
				</div>
			{:else}
				<div class="ps-empty-center">
					<div role="status" class="ps-empty-card" data-testid="deck-empty">
						<Mascot agent="sora" size={32} live mood={soraWorking ? 'thinking' : 'idle'} />
						<h2 class="ps-empty-title">{m.studio_deck_empty_title()}</h2>
						<p class="ps-empty-body">{m.studio_deck_empty_body()}</p>
					</div>
				</div>
			{/if}

			<div class="ps-m-dock">
				{#if hasDeck && deck && !isLoading && !safeStageError}
					<div class="ps-m-actions">
						<div class="ps-m-actions-pair">
							<Button variant="secondary" size="lg" width="full" href={presentHref} target="_blank">
								<Icon icon={Play} size={15} />
								<span>{m.studio_present()}</span>
							</Button>
							<Button variant="secondary" size="lg" width="full" onclick={openExport}>
								<Icon icon={Download} size={15} />
								<span>{m.studio_export()}</span>
							</Button>
						</div>
						{#if isApproved}
							<Button variant="secondary" size="lg" width="full" disabled>
								<Icon icon={Check} size={15} />
								<span>{m.studio_approved()}</span>
							</Button>
						{:else}
							<Button variant="primary" size="lg" width="full" loading={approving} onclick={() => void approve()}>
								<Icon icon={Check} size={15} />
								<span>{m.studio_phone_approve()}</span>
							</Button>
						{/if}
					</div>
				{/if}

				<button type="button" class="ps-ask-bar" onclick={() => (asking = true)}>
					<Mascot agent="sora" size={20} live mood={soraMood} />
					<span class="ps-ask-copy">{m.studio_ask_sora()}</span>
				</button>
			</div>
		</section>
	{:else}
		<div class="ps-desk-shell">
			<section aria-label={m.studio_presentation()} class="ps-desk-main">
				<div class="ps-topbar-wrap">
					<TopBar>
						{#snippet leading()}
							<a href="/projects" class="ps-desk-back" aria-label={m.nav_projects()}>
								<Icon icon={ChevronLeft} size={16} />
							</a>
							<div class="ps-head-copy">
								<h1 class="ps-h1">{projectName}</h1>
								<p class="ps-sub">{sub}</p>
							</div>
						{/snippet}
						{#snippet trailing()}
							{#if !desktop}
								<Button variant="secondary" size="sm" onclick={() => (tabletChatOpen = true)}>
									<Mascot agent="sora" size={16} live={false} />
									<span>{m.studio_sora_panel()}</span>
								</Button>
							{/if}
							{#if hasDeck && deck}
								<Button variant="ghost" size="sm" href={presentHref} target="_blank">
									<Icon icon={Play} size={14} />
									<span>{m.studio_present()}</span>
								</Button>
								<Button variant="secondary" size="sm" onclick={openExport}>
									<Icon icon={Download} size={14} />
									<span>{m.studio_export()}</span>
								</Button>
								{#if isApproved}
									<Badge tone="accent">
										<Icon icon={Check} size={12} />
										<span>{m.studio_approved_version({ version: String(deck.version) })}</span>
									</Badge>
								{:else}
									<Button variant="primary" size="sm" loading={approving} onclick={() => void approve()}>
										<Icon icon={Check} size={14} />
										<span>{m.studio_approve_version({ version: String(deck.version) })}</span>
									</Button>
								{/if}
							{/if}
						{/snippet}
					</TopBar>
				</div>

				{#if isLoading}
					<div class="ps-desk-body" data-testid="deck-loading" aria-busy="true" role="status">
						<div class="ps-rail" aria-hidden="true">
							{#each [1, 2, 3] as slot (slot)}
								<div class="ps-skel-thumb">
									<Skeleton shape="card" width="112px" height="63px" />
								</div>
							{/each}
						</div>
						<div class="ps-stage-col" data-nv-scroll data-nv-dot-canvas>
							<div class="ps-stage-inner">
								<div class="ps-skel-stage">
									<Skeleton shape="card" width="100%" height="100%" />
								</div>
								<div class="ps-loading-meta">
									<Mascot agent="sora" size={32} live mood="thinking" />
									<span class="ps-loading-copy">{m.studio_deck_making()}</span>
								</div>
							</div>
						</div>
					</div>
				{:else if hasDeck && deck}
					<div class="ps-desk-body">
						<nav bind:this={strip} aria-label={m.studio_slides()} class="ps-rail" data-nv-scroll>
							<h2 class="ps-rail-heading">{m.studio_slides()}</h2>
							{#each slides as item, index (index)}
								<button
									type="button"
									data-slide={index}
									aria-current={index === current ? 'true' : undefined}
									aria-label={cleanMiddot(
										m.studio_slide_label({
											number: String(index + 1),
											title: cleanMiddot(item.title || m.studio_slide_untitled()),
										}),
									)}
									class="ps-thumb"
									data-active={index === current ? 'true' : undefined}
									onclick={() => show(index)}
								>
									<span class="ps-thumb-num">{index + 1}</span>
									<span class="ps-thumb-box">
										<iframe
											title=""
											tabindex="-1"
											loading="lazy"
											sandbox="allow-scripts"
											src={slideSrc(deck.preview_token, index)}
											class="ps-thumb-frame"
										></iframe>
									</span>
								</button>
							{/each}
						</nav>

						<div class="ps-stage-col" data-nv-scroll data-nv-dot-canvas>
							{#if approveError}
								<div class="ps-banner-wrap">
									<StateBanner
										kind="error"
										title={approveError}
										actionLabel={m.studio_export_try_again()}
										onAction={() => void approve()}
									/>
								</div>
							{/if}

							{#if safeStageError}
								<div class="ps-stage-error">
									<div class="ps-error-box">
										<StateBanner
											kind="error"
											title={safeStageError}
											detail={m.studio_export_nothing_charged()}
											actionLabel={m.studio_export_try_again()}
											onAction={reloadStage}
										/>
									</div>
								</div>
							{:else}
								<div class="ps-stage-inner">
									<div class="ps-stage-frame">
										{#key stageReloadKey}
											<iframe
												bind:this={stage}
												title={activeSlideLabel}
												sandbox="allow-scripts"
												src={slideSrc(deck.preview_token, 0)}
												onload={handleStageLoad}
												onerror={handleStageError}
												class="ps-desk-iframe"
											></iframe>
										{/key}
										{#if !stageLoaded}
											<div class="ps-stage-skel" aria-hidden="true">
												<Skeleton shape="card" width="100%" height="100%" />
											</div>
										{/if}
									</div>

									<div class="ps-desk-nav">
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.studio_slide_previous()}
											disabled={current <= 0}
											onclick={() => show(current - 1)}
										>
											<Icon icon={ChevronLeft} size={16} />
										</Button>
										<span class="ps-counter">{current + 1} / {slides.length}</span>
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.studio_slide_next()}
											disabled={current >= slides.length - 1}
											onclick={() => show(current + 1)}
										>
											<Icon icon={ChevronRight} size={16} />
										</Button>
										<span class="ps-nav-sep" aria-hidden="true"></span>
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.studio_pen_retry()}
											onclick={reloadStage}
										>
											<Icon icon={RotateCw} size={14} />
										</Button>
									</div>

									<section aria-label={m.studio_notes()} class="ps-notes-card">
										<h2 class="ps-notes-label">{m.studio_notes()}</h2>
										<p class="ps-notes-body" data-empty={!slides[current]?.notes ? 'true' : undefined}>
											{cleanMiddot(slides[current]?.notes || m.studio_notes_none())}
										</p>
									</section>
								</div>
							{/if}
						</div>
					</div>
				{:else if safeStageError}
					<div class="ps-desk-body">
						<div class="ps-stage-col" data-nv-scroll data-nv-dot-canvas>
							<div class="ps-stage-error">
								<div class="ps-error-box">
									<StateBanner
										kind="error"
										title={safeStageError}
										detail={m.studio_export_nothing_charged()}
										actionLabel={m.studio_export_try_again()}
										onAction={reloadStage}
									/>
								</div>
							</div>
						</div>
					</div>
				{:else}
					<div class="ps-empty-center">
						<div role="status" class="ps-empty-card" data-testid="deck-empty">
							<Mascot agent="sora" size={32} live mood={soraWorking ? 'thinking' : 'idle'} />
							<h2 class="ps-empty-title">{m.studio_deck_empty_title()}</h2>
							<p class="ps-empty-body">{m.studio_deck_empty_body()}</p>
						</div>
					</div>
				{/if}
			</section>

			{#if desktop}
				<aside aria-label={m.studio_sora_panel()} class="ps-sora-aside">
					<div class="ps-sora-head">
						<Mascot agent="sora" size={20} live mood={soraMood} />
						<span class="ps-sora-name">{m.studio_sora_panel()}</span>
					</div>
					<div class="ps-chat-body">
						<ChatView
							{data}
							pane
							placeholder={m.studio_message_sora()}
							onevent={handleChatEvent}
							after={soraIdlePrompt}
						/>
					</div>
				</aside>
			{/if}
		</div>

		{#if !desktop}
			<Dialog bind:open={tabletChatOpen} title={projectName} subtitle={m.studio_sora_panel()} size="lg">
				<div class="ps-tablet-chat">
					<ChatView
						{data}
						pane
						placeholder={m.studio_message_sora()}
						onevent={handleChatEvent}
						after={soraIdlePrompt}
					/>
				</div>
			</Dialog>
		{/if}
	{/if}

	{#if deck}
		<Dialog
			bind:open={exportOpen}
			title={m.studio_export_title({ version: String(deck.version) })}
			subtitle={m.studio_export_pick()}
			size="sm"
		>
			<div class="ps-export-list">
				<button
					type="button"
					class="ps-export-opt"
					disabled={exportJob?.status === 'running'}
					onclick={() => void runExport('pdf')}
				>
					<span class="ps-export-ic" aria-hidden="true">
						<Icon icon={FileText} size={18} />
					</span>
					<span class="ps-export-copy">
						<span class="ps-export-name">{m.studio_export_pdf()}</span>
						<span class="ps-export-hint">{m.studio_export_pdf_pages()}</span>
					</span>
					<Icon icon={Download} size={15} />
				</button>

				<button
					type="button"
					class="ps-export-opt"
					disabled={exportJob?.status === 'running'}
					onclick={() => void runExport('pptx')}
				>
					<span class="ps-export-ic" aria-hidden="true">
						<Icon icon={Presentation} size={18} />
					</span>
					<span class="ps-export-copy">
						<span class="ps-export-name">{m.studio_export_pptx()}</span>
						<span class="ps-export-hint">{m.studio_export_notes_kept()}</span>
					</span>
					<Icon icon={Download} size={15} />
				</button>
			</div>

			{#if exportJob}
				{#if exportJob.status === 'failed'}
					<StateBanner
						kind="error"
						title={m.studio_export_failed({ kind: exportKindLabel(exportJob.format) })}
						detail={exportJob.error}
						actionLabel={m.studio_export_try_again()}
						onAction={() => exportJob && void runExport(exportJob.format)}
					/>
				{:else}
					<ProgressBlock
						kind="task"
						agent="sora"
						title={exportJob.status === 'running'
							? m.studio_export_making({ kind: exportKindLabel(exportJob.format) })
							: m.studio_export_ready({ kind: exportKindLabel(exportJob.format) })}
						detail={exportJob.detail}
						status={exportJob.status}
						progress={exportJob.progress}
					/>
					{#if exportJob.status === 'done' && exportJob.file}
						<div class="ps-export-actions">
							<Button
								variant="primary"
								size="lg"
								width="full"
								onclick={() => exportJob?.file && saveFile(exportJob.file.blob, exportJob.file.name)}
							>
								<Icon icon={Download} size={15} />
								<span>{m.studio_export_download()}</span>
							</Button>
							<Button
								variant="secondary"
								size="lg"
								width="full"
								onclick={() => exportJob && void runExport(exportJob.format)}
							>
								<Icon icon={RotateCw} size={14} />
								<span>Export again</span>
							</Button>
						</div>
					{/if}
				{/if}
			{/if}
		</Dialog>
	{/if}

	{#if toastItems.length > 0}
		<Toast items={toastItems} />
	{/if}
</div>

<style>
	.ps-root {
		display: flex;
		width: 100%;
		height: 100dvh;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.ps-desk-shell {
		display: flex;
		flex: 1;
		min-height: 0;
		width: 100%;
		overflow: hidden;
	}

	.ps-desk-main {
		display: flex;
		min-width: 0;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
	}

	.ps-desk-back {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		margin-inline-start: -4px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
		text-decoration: none;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-desk-back:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.ps-desk-back:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ps-head-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ps-h1 {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ps-sub {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		line-height: 1.3;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.ps-topbar-wrap {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
		width: 100%;
		background: var(--nv-bg);
	}

	.ps-banner-wrap {
		width: 100%;
		max-width: 1040px;
		padding-bottom: 12px;
		flex-shrink: 0;
	}

	.ps-desk-body {
		position: relative;
		z-index: 1;
		isolation: isolate;
		display: flex;
		flex: 1;
		min-height: 0;
		overflow: hidden;
	}

	.ps-rail {
		display: flex;
		width: 168px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 12px 8px;
		border-right: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ps-rail-heading {
		margin: 0;
		padding: 4px 8px 8px;
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
	}

	.ps-skel-thumb {
		padding: 8px;
		display: flex;
		justify-content: flex-end;
	}

	.ps-thumb {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding: 8px;
		border-radius: var(--nv-r-md);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-touch-callout: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			box-shadow var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-rail .ps-thumb {
		width: 100%;
		box-sizing: border-box;
	}

	.ps-thumb:active {
		transform: scale(0.97);
	}

	.ps-thumb[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
		color: var(--nv-text);
	}

	.ps-thumb[data-active='true'] .ps-thumb-box {
		box-shadow: 0 0 0 2px var(--nv-accent);
	}

	.ps-root:not([data-theme='light']) .ps-thumb[data-active='true'] {
		background: var(--nv-elevated);
		border-color: var(--nv-border-strong);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	@media (hover: hover) and (pointer: fine) {
		.ps-thumb:not([data-active='true']):hover {
			background: var(--nv-surface-hover);
		}
	}

	.ps-thumb-num {
		width: 16px;
		flex-shrink: 0;
		text-align: right;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ps-thumb[data-active='true'] .ps-thumb-num {
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ps-thumb-box {
		--ps-thumb-w: 112px;
		--ps-thumb-scale: 0.0875;
		position: relative;
		width: var(--ps-thumb-w);
		aspect-ratio: 16 / 9;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface);
		box-shadow: 0 0 0 1px var(--nv-img-outline) inset;
		pointer-events: none;
	}

	.ps-m-strip .ps-thumb-box {
		--ps-thumb-w: 96px;
		--ps-thumb-scale: 0.075;
	}

	.ps-thumb-frame {
		position: absolute;
		top: 0;
		left: 0;
		display: block;
		width: 1280px;
		height: 720px;
		border: 0;
		transform: scale(var(--ps-thumb-scale));
		transform-origin: top left;
		pointer-events: none;
	}

	.ps-stage-col {
		display: flex;
		min-width: 0;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		align-items: center;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 24px 32px;
	}

	.ps-stage-error {
		display: flex;
		flex: 1;
		width: 100%;
		min-height: 0;
		align-items: center;
		justify-content: center;
	}

	.ps-stage-inner {
		display: flex;
		width: 100%;
		max-width: 960px;
		margin-block: auto;
		flex-direction: column;
		align-items: center;
		gap: 16px;
	}

	.ps-stage-frame {
		position: relative;
		width: 100%;
		aspect-ratio: 16 / 9;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
		box-shadow: var(--nv-shadow-float);
	}

	.ps-desk-iframe {
		display: block;
		width: 100%;
		height: 100%;
		border: 0;
	}

	.ps-stage-skel {
		position: absolute;
		inset: 0;
		pointer-events: none;
	}

	.ps-desk-nav {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 4px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	.ps-nav-sep {
		width: 1px;
		height: 16px;
		margin-inline: 2px;
		background: var(--nv-border);
	}

	.ps-counter {
		min-width: 48px;
		padding-inline: 4px;
		text-align: center;
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.ps-notes-card {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
		padding: 12px 16px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ps-notes-label {
		margin: 0;
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
	}

	.ps-notes-body {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
		overflow-wrap: anywhere;
	}

	.ps-notes-body[data-empty='true'] {
		color: var(--nv-text-3);
	}

	.ps-sora-aside {
		display: flex;
		width: 340px;
		flex-shrink: 0;
		min-height: 0;
		flex-direction: column;
		border-left: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ps-sora-head {
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding-inline: 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ps-sora-name {
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ps-chat-body {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
	}

	.ps-chat-body :global(.cv-v4-live-step .cv-v4-step-time),
	.ps-tablet-chat :global(.cv-v4-live-step .cv-v4-step-time) {
		display: none;
	}

	.ps-sora-idle {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		margin: 24px 0 8px;
		padding: 20px 16px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		text-align: center;
	}

	.ps-sora-idle-title {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ps-sora-idle-body {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ps-tablet-chat {
		display: flex;
		height: 62dvh;
		min-height: 360px;
		flex-direction: column;
		overflow: hidden;
	}

	.ps-empty-center {
		display: flex;
		flex: 1;
		min-height: 0;
		align-items: center;
		justify-content: center;
		padding: 24px 16px;
	}

	.ps-empty-card {
		display: flex;
		width: 100%;
		max-width: 380px;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		padding: 24px 20px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-card);
		text-align: center;
	}

	.ps-empty-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ps-empty-body {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ps-error-box {
		width: 100%;
		max-width: 480px;
	}

	.ps-skel-stage {
		width: 100%;
		aspect-ratio: 16 / 9;
		border-radius: var(--nv-r-md);
		overflow: hidden;
	}

	.ps-loading-meta {
		display: flex;
		align-items: center;
		gap: 12px;
		padding-top: 4px;
	}

	.ps-loading-copy {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ps-mobile-shell {
		display: flex;
		flex: 1;
		min-height: 0;
		width: 100%;
		flex-direction: column;
		overflow: hidden;
	}

	.ps-back-link {
		display: inline-flex;
		min-height: 44px;
		align-items: center;
		gap: 4px;
		margin-inline-start: -8px;
		padding-inline: 4px 12px;
		border-radius: var(--nv-r-md);
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
		text-decoration: none;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-back-link:active {
		transform: scale(0.97);
	}

	.ps-m-back-btn {
		display: inline-flex;
		min-width: 44px;
		min-height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		margin-inline-start: -8px;
		border: 0;
		border-radius: var(--nv-r-pill);
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-m-back-btn:active {
		transform: scale(0.97);
	}

	.ps-sora-inline {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ps-m-header {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 2px;
		padding: 8px 16px 12px;
	}

	.ps-m-title {
		margin: 0;
		font-size: 20px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.ps-m-sub {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.ps-m-alert {
		padding: 0 16px 12px;
		flex-shrink: 0;
	}

	.ps-m-scroll {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.ps-m-loading {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 0 16px 16px;
	}

	.ps-m-stage-pad {
		width: 100%;
		padding: 8px 16px 4px;
		box-sizing: border-box;
		flex-shrink: 0;
	}

	.ps-m-stage {
		position: relative;
		isolation: isolate;
		width: 100%;
		aspect-ratio: 16 / 9;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		box-shadow: 0 0 0 1px var(--nv-img-outline) inset;
	}

	.ps-m-iframe {
		display: block;
		width: 100%;
		height: 100%;
		border: 0;
		border-radius: inherit;
		pointer-events: none;
	}

	.ps-swipe {
		position: absolute;
		inset: 0;
		touch-action: pan-y;
	}

	.ps-m-nav {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 4px 16px;
	}

	.ps-m-strip {
		display: flex;
		width: 100%;
		max-width: 100%;
		box-sizing: border-box;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		overflow-x: auto;
		overflow-y: hidden;
		padding: 8px 16px;
		scroll-padding-inline: 16px;
		-webkit-overflow-scrolling: touch;
		touch-action: pan-x pan-y;
	}

	.ps-m-strip .ps-thumb {
		padding: 4px 8px;
		gap: 4px;
	}

	.ps-m-notes-pad {
		padding: 12px 16px 16px;
		flex-shrink: 0;
	}

	.ps-m-dock {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 12px;
		padding: 12px 16px calc(12px + env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ps-m-actions {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ps-m-actions-pair {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		gap: 8px;
	}

	.ps-ask-bar {
		display: flex;
		min-height: 48px;
		width: 100%;
		align-items: center;
		gap: 12px;
		padding: 0 16px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
		color: var(--nv-text-2);
		font: inherit;
		font-size: var(--nv-text-body);
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-touch-callout: none;
		transition:
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-ask-bar:active {
		transform: scale(0.98);
	}

	.ps-ask-copy {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ps-export-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ps-export-opt {
		display: flex;
		min-height: 56px;
		width: 100%;
		align-items: center;
		gap: 12px;
		padding: 12px 16px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
		color: var(--nv-text);
		font: inherit;
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-export-opt:active:not(:disabled) {
		transform: scale(0.98);
	}

	.ps-export-opt:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	@media (hover: hover) and (pointer: fine) {
		.ps-export-opt:hover:not(:disabled) {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
		}
	}

	.ps-export-ic {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.ps-export-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ps-export-name {
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ps-export-actions {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ps-mobile-shell :global(textarea),
	.ps-mobile-shell :global(input:not([type='range'])) {
		font-size: 16px;
	}

	@media (max-width: 640px) {
		.ps-chat-body :global(textarea),
		.ps-tablet-chat :global(textarea) {
			font-size: 16px;
		}
	}

	.ps-export-hint {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}
</style>
