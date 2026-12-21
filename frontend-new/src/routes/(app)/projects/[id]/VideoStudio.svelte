<script lang="ts">
	import '$lib/ui/tokens.css';
	import { untrack } from 'svelte';
	import {
		Check,
		ChevronLeft,
		Download,
		Maximize2,
		Pause,
		Play,
		RotateCcw,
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
	import {
		clock,
		readVideoState,
		sceneLength,
		videoLength,
		videoSpec,
		videoSrc,
		type VideoState,
	} from '$lib/design/video';
	import { exportVersion, fileSize, saveFile } from '$lib/design/studioExport';
	import { approveVersion } from '$lib/design/studioApprove';
	import { phoneView } from '$lib/phone.svelte';
	import type { PageData } from './$types';

	type ExportJob = {
		status: 'running' | 'done' | 'failed';
		progress: number;
		detail: string;
		file?: { blob: Blob; name: string; size: number };
		error?: string;
	};

	type Props = {
		data: Extract<PageData, { kind: 'video' }>;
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

	const video = $derived(data.studio.video);
	let live = $state<VideoState | null>(null);
	const shown = $derived(
		live ?? (data.studio.outline ? { ...data.studio.outline, time: 0, playing: false, scene: '' } : null),
	);
	const scenes = $derived(shown?.scenes ?? []);
	const current = $derived(scenes.findLastIndex((item) => (shown?.time ?? 0) >= item.start));
	const activeScene = $derived(current >= 0 ? scenes[current] : null);
	const parts = $derived(scenes.length ? scenes : shown ? [{ start: 0, duration: shown.duration }] : []);
	const activePartIndex = $derived(
		parts.findLastIndex((part) => (shown?.time ?? 0) >= part.start),
	);

	let frame = $state<HTMLIFrameElement>();
	let stageWidth = $state(0);
	let stageHeight = $state(0);
	let belowHeight = $state(0);
	let frameLoaded = $state(false);
	let frameFailed = $state(false);
	let frameReloadKey = $state(0);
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
		void video?.preview_token;
		void frameReloadKey;
		frameLoaded = false;
		frameFailed = false;
		const timer = setTimeout(() => {
			frameLoaded = true;
		}, 900);
		return () => clearTimeout(timer);
	});

	const aspect = $derived(shown && shown.height > 0 ? shown.width / shown.height : 16 / 9);
	const deskFrameWidth = $derived(
		stageWidth > 0 && stageHeight > 0
			? Math.max(
					240,
					Math.min(
						stageWidth - 48,
						Math.max(180, stageHeight - 48 - 16 - belowHeight) * aspect,
						960,
					),
				)
			: 0,
	);
	const deskColumnWidth = $derived(
		stageWidth > 0
			? Math.min(stageWidth - 48, Math.max(deskFrameWidth, Math.min(460, stageWidth - 48)))
			: 0,
	);

	const approvedVersion = $derived(approved ?? data.studio.approval?.version ?? null);
	const isApproved = $derived(Boolean(video && approvedVersion === video.version));
	const isLoading = $derived(loading);
	const showSoraIdle = $derived(data.messages.length === 0 && !chatStarted && !soraWorking);
	const projectName = $derived(cleanMiddot(data.project.name));
	const soraMood = $derived<'thinking' | 'happy' | 'idle'>(
		soraWorking || isLoading ? 'thinking' : isApproved ? 'happy' : 'idle',
	);

	const sub = $derived.by(() => {
		if (!video) return cleanMiddot(m.studio_video_making());
		const length = videoLength(shown?.duration ?? 0);
		const version = String(video.version);
		return cleanMiddot(
			scenes.length === 1
				? m.studio_video_sub_one({ length, version })
				: m.studio_video_sub({ count: String(scenes.length), length, version }),
		);
	});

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
			: frameFailed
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

	function partProgress(part: { start: number; duration: number }): number {
		const time = shown?.time ?? 0;
		return Math.max(0, Math.min(1, (time - part.start) / Math.max(1, part.duration)));
	}

	function send(action: 'play' | 'pause' | 'seek' | 'state', ms?: number) {
		frame?.contentWindow?.postMessage({ type: 'nomi-video', action, ms }, '*');
	}

	function seek(ms: number) {
		if (live) {
			live = { ...live, time: ms };
		} else if (data.studio.outline) {
			live = { ...data.studio.outline, time: ms, playing: false, scene: '' };
		}
		send('seek', ms);
	}

	function restart() {
		seek(0);
		send('play');
	}

	function onmessage(event: MessageEvent) {
		if (!frame || event.source !== frame.contentWindow) return;
		const parsed = readVideoState(event.data);
		if (parsed) live = parsed;
	}

	function handleFrameLoad() {
		frameLoaded = true;
		frameFailed = false;
		send('state');
	}

	function handleFrameError() {
		frameLoaded = true;
		frameFailed = true;
	}

	function reloadFrame() {
		frameFailed = false;
		frameReloadKey += 1;
		onretry?.();
	}

	async function approve() {
		if (!video || approving) return;
		approving = true;
		approveError = '';
		const kept = await approveVersion(data.project.session_id, video.version, fetcher ?? fetch);
		approving = false;
		if (kept) {
			approved = video.version;
			pushLocalToast(m.studio_approved_version({ version: String(video.version) }), 'ok');
		} else {
			approveError = m.studio_approve_failed();
		}
	}

	function openExport() {
		exportOpen = true;
		if (!exportJob) {
			void runExport();
		}
	}

	async function runExport() {
		if (!video) return;
		const version = video.version;
		const kind = m.studio_export_kind_mp4();
		exportJob = {
			status: 'running',
			progress: 0.2,
			detail: m.studio_export_making_detail({ version: String(version) }),
		};

		const timer = setInterval(() => {
			if (exportJob && exportJob.status === 'running' && exportJob.progress < 0.86) {
				exportJob = { ...exportJob, progress: Math.min(0.86, exportJob.progress + 0.12) };
			}
		}, 500);

		const made = await exportVersion(data.project.session_id, version, 'mp4', fetcher ?? fetch);
		clearInterval(timer);

		if (made.ok) {
			const sizeLabel = formatExportSize(made.size);
			const summary = sizeLabel ? `${cleanMiddot(made.name)} · ${sizeLabel}` : cleanMiddot(made.name);
			exportJob = {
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
				action: { label: m.studio_export_try_again(), onclick: () => void runExport() },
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
<svelte:window {onmessage} />

{#snippet soraIdlePrompt()}
	{#if showSoraIdle}
		<div class="vs-sora-idle" data-testid="sora-idle-prompt">
			<Mascot agent="sora" size={32} live mood="idle" />
			<p class="vs-sora-idle-title">Ask Sora to refine this video</p>
			<p class="vs-sora-idle-body">
				Adjust pacing, rewrite scene captions, swap shots, or tighten the opening hook.
			</p>
		</div>
	{/if}
{/snippet}

<div class="vs-root" data-nv-root data-theme={theme}>
	{#if phone.current && asking}
		<div class="vs-mobile-shell">
			<div class="vs-topbar-wrap">
				<TopBar>
					{#snippet leading()}
						<button
							type="button"
							class="vs-m-back-btn"
							aria-label={m.mobile_back()}
							onclick={() => (asking = false)}
						>
							<Icon icon={ChevronLeft} size={20} />
						</button>
						<div class="vs-head-copy">
							<h1 class="vs-h1">{projectName}</h1>
							<span class="vs-sora-inline">
								<Mascot agent="sora" size={20} live mood={soraMood} />
								<span>{m.studio_sora_panel()}</span>
							</span>
						</div>
					{/snippet}
				</TopBar>
			</div>
			<div class="vs-chat-body">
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
		<section aria-label={m.studio_video()} class="vs-mobile-shell">
			<div class="vs-topbar-wrap">
				<TopBar>
					{#snippet leading()}
						<a href="/projects" class="vs-back-link">
							<Icon icon={ChevronLeft} size={18} />
							<span>{m.nav_projects()}</span>
						</a>
					{/snippet}
					{#snippet trailing()}
						{#if exportJob?.status === 'running'}
							<Badge tone="warn" dot>{m.studio_export_kind_mp4()}</Badge>
						{/if}
					{/snippet}
				</TopBar>
			</div>

			<div class="vs-m-header">
				<h1 class="vs-m-title">{projectName}</h1>
				<p class="vs-m-sub">{sub}</p>
			</div>

			{#if isLoading}
				<div class="vs-m-scroll" data-nv-scroll>
					<div class="vs-m-loading" data-testid="video-loading" aria-busy="true" role="status">
						<div class="vs-skel-stage">
							<Skeleton shape="card" width="100%" height="100%" />
						</div>
						<div class="vs-loading-meta">
							<Mascot agent="sora" size={32} live mood="thinking" />
							<span class="vs-loading-copy">{m.studio_video_making()}</span>
						</div>
						<Skeleton shape="line" width="60%" height="14px" />
						<Skeleton shape="line" width="90%" height="14px" />
					</div>
				</div>
			{:else if safeStageError}
				<div class="vs-m-scroll" data-nv-scroll>
					{#if approveError}
						<div class="vs-m-alert">
							<StateBanner
								kind="error"
								title={approveError}
								actionLabel={m.studio_export_try_again()}
								onAction={() => void approve()}
							/>
						</div>
					{/if}
					<div class="vs-m-alert">
						<StateBanner
							kind="error"
							title={safeStageError}
							detail={m.studio_export_nothing_charged()}
							actionLabel={m.studio_export_try_again()}
							onAction={reloadFrame}
						/>
					</div>
				</div>
			{:else if video && shown}
				<div class="vs-m-scroll" data-nv-scroll>
					{#if approveError}
						<div class="vs-m-alert">
							<StateBanner
								kind="error"
								title={approveError}
								actionLabel={m.studio_export_try_again()}
								onAction={() => void approve()}
							/>
						</div>
					{/if}
					<div class="vs-m-stage-pad">
						<div class="vs-m-stage-shell" style={`--vs-aspect:${aspect}`}>
							{#key frameReloadKey}
								<iframe
									bind:this={frame}
									title={m.studio_video_frame({ title: projectName })}
									sandbox="allow-scripts"
									src={videoSrc(video.preview_token)}
									onload={handleFrameLoad}
									onerror={handleFrameError}
									class="vs-iframe"
								></iframe>
							{/key}
							{#if !frameLoaded}
								<div class="vs-stage-skel" aria-hidden="true">
									<Skeleton shape="card" width="100%" height="100%" />
								</div>
							{/if}
						</div>
					</div>

					<div class="vs-m-controls">
						<div class="vs-controls-card vs-m-controls-card">
							<div class="vs-scrubber-wrap">
								<div class="vs-scrubber-track" aria-hidden="true">
									{#each parts as part, idx (idx)}
										<span
											data-part="scene"
											class="vs-seg"
											data-played={idx < activePartIndex ? 'true' : undefined}
											style={`flex-grow:${Math.max(1, part.duration)}`}
										>
											{#if idx === activePartIndex}
												<span
													class="vs-seg-fill"
													style={`transform:scaleX(${partProgress(part)})`}
												></span>
												<span
													data-part="playhead"
													class="vs-playhead"
													style={`inset-inline-start:${partProgress(part) * 100}%`}
												></span>
											{/if}
										</span>
									{/each}
								</div>
								<input
									type="range"
									min="0"
									max={shown.duration}
									step="100"
									value={shown.time}
									aria-label={m.studio_scrubber()}
									aria-valuetext={m.studio_scrubber_value({
										time: clock(shown.time),
										length: clock(shown.duration),
									})}
									oninput={(event) => seek(Number(event.currentTarget.value))}
									class="vs-range"
								/>
							</div>

							<div class="vs-transport-row vs-transport-mobile">
								<div class="vs-transport-group">
									{#if shown.playing}
										<button
											type="button"
											class="vs-ctl-btn vs-ctl-mobile"
											aria-label={m.studio_pause()}
											onclick={() => send('pause')}
										>
											<Icon icon={Pause} size={18} />
										</button>
									{:else}
										<button
											type="button"
											class="vs-ctl-btn vs-ctl-mobile"
											aria-label={m.studio_play()}
											onclick={() => send('play')}
										>
											<Icon icon={Play} size={18} />
										</button>
									{/if}
									<button
										type="button"
										class="vs-ctl-btn vs-ctl-mobile vs-ctl-muted"
										aria-label={m.studio_restart()}
										onclick={restart}
									>
										<Icon icon={RotateCcw} size={16} />
									</button>
									<span class="vs-time">{clock(shown.time)} / {clock(shown.duration)}</span>
								</div>

								<div class="vs-transport-group">
									<span class="vs-spec">{cleanMiddot(videoSpec(shown.width, shown.height, shown.fps))}</span>
									<button
										type="button"
										class="vs-ctl-btn vs-ctl-mobile vs-ctl-muted"
										aria-label={m.studio_full_screen()}
										onclick={() => void frame?.requestFullscreen?.()}
									>
										<Icon icon={Maximize2} size={16} />
									</button>
								</div>
							</div>
						</div>
					</div>

					<nav aria-label={m.studio_scenes()} class="vs-m-scenes">
						{#each scenes as item, index (item.id || index)}
							<button
								type="button"
								aria-current={index === current ? 'true' : undefined}
								aria-label={m.studio_scene_label({
									number: String(index + 1),
									name: item.name,
									at: clock(item.start),
									length: sceneLength(item.duration),
								})}
								class="vs-scene-row vs-scene-mobile"
								data-active={index === current ? 'true' : undefined}
								onclick={() => seek(item.start)}
							>
								<span class="vs-scene-time">{clock(item.start)}</span>
								<span class="vs-scene-name">{item.name}</span>
								<span class="vs-scene-len">{sceneLength(item.duration)}</span>
							</button>
						{/each}
					</nav>

					{#if activeScene}
						<div class="vs-m-notes-pad">
							<section
								aria-label={m.studio_scene_notes({
									number: String(current + 1),
									name: activeScene.name,
									length: sceneLength(activeScene.duration),
								})}
								class="vs-notes-card"
							>
								<h2 class="vs-notes-label">
									{m.studio_scene_notes({
										number: String(current + 1),
										name: activeScene.name,
										length: sceneLength(activeScene.duration),
									})}
								</h2>
								<p class="vs-notes-body" data-empty={!activeScene.notes ? 'true' : undefined}>
									{activeScene.notes || m.studio_scene_notes_none()}
								</p>
							</section>
						</div>
					{/if}
				</div>
			{:else}
				<div class="vs-empty-center">
					<div role="status" class="vs-empty-card" data-testid="video-empty">
						<Mascot agent="sora" size={32} live mood={soraWorking ? 'thinking' : 'idle'} />
						<h2 class="vs-empty-title">{m.studio_video_empty_title()}</h2>
						<p class="vs-empty-body">{m.studio_video_empty_body()}</p>
					</div>
				</div>
			{/if}

			<div class="vs-m-dock">
				{#if video && shown && !isLoading && !safeStageError}
					<div class="vs-m-actions-pair">
						<Button variant="secondary" size="lg" width="full" onclick={openExport}>
							<Icon icon={Download} size={15} />
							<span>{m.studio_export_mp4()}</span>
						</Button>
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

				<button type="button" class="vs-ask-bar" onclick={() => (asking = true)}>
					<Mascot agent="sora" size={20} live mood={soraMood} />
					<span class="vs-ask-copy">{m.studio_ask_sora()}</span>
				</button>
			</div>
		</section>
	{:else}
		<div class="vs-desk-shell">
			<section aria-label={m.studio_video()} class="vs-desk-main">
				<div class="vs-topbar-wrap">
					<TopBar>
						{#snippet leading()}
							<a href="/projects" class="vs-desk-back" aria-label={m.nav_projects()}>
								<Icon icon={ChevronLeft} size={16} />
							</a>
							<div class="vs-head-copy">
								<h1 class="vs-h1">{projectName}</h1>
								<p class="vs-sub">{sub}</p>
							</div>
						{/snippet}
						{#snippet trailing()}
							{#if !desktop}
								<Button variant="secondary" size="sm" onclick={() => (tabletChatOpen = true)}>
									<Mascot agent="sora" size={16} live={false} />
									<span>{m.studio_sora_panel()}</span>
								</Button>
							{/if}
							{#if video}
								<Button variant="secondary" size="sm" onclick={openExport}>
									<Icon icon={Download} size={14} />
									<span>{m.studio_export_mp4()}</span>
								</Button>
								{#if isApproved}
									<Badge tone="accent">
										<Icon icon={Check} size={12} />
										<span>{m.studio_approved_version({ version: String(video.version) })}</span>
									</Badge>
								{:else}
									<Button variant="primary" size="sm" loading={approving} onclick={() => void approve()}>
										<Icon icon={Check} size={14} />
										<span>{m.studio_approve_version({ version: String(video.version) })}</span>
									</Button>
								{/if}
							{/if}
						{/snippet}
					</TopBar>
				</div>

				{#if isLoading}
					<div class="vs-desk-body" data-testid="video-loading" aria-busy="true" role="status">
						<div class="vs-rail" aria-hidden="true">
							<Skeleton shape="line" width="64px" height="12px" />
							<Skeleton shape="line" width="100%" height="34px" />
							<Skeleton shape="line" width="100%" height="34px" />
						</div>
						<div class="vs-stage-col" data-nv-scroll>
							<div class="vs-loading-stage">
								<div class="vs-skel-stage">
									<Skeleton shape="card" width="100%" height="100%" />
								</div>
								<div class="vs-loading-meta">
									<Mascot agent="sora" size={32} live mood="thinking" />
									<span class="vs-loading-copy">{m.studio_video_making()}</span>
								</div>
							</div>
						</div>
					</div>
				{:else if video && shown}
					<div class="vs-desk-body">
						<nav aria-label={m.studio_scenes()} class="vs-rail" data-nv-scroll>
							<h2 class="vs-rail-heading">{m.studio_scenes()}</h2>
							{#each scenes as item, index (item.id || index)}
								<button
									type="button"
									aria-current={index === current ? 'true' : undefined}
									aria-label={cleanMiddot(
										m.studio_scene_label({
											number: String(index + 1),
											name: cleanMiddot(item.name),
											at: clock(item.start),
											length: sceneLength(item.duration),
										}),
									)}
									class="vs-scene-row"
									data-active={index === current ? 'true' : undefined}
									onclick={() => seek(item.start)}
								>
									<span class="vs-scene-dot" aria-hidden="true"></span>
									<span class="vs-scene-main">
										<span class="vs-scene-name">{cleanMiddot(item.name)}</span>
										<span class="vs-scene-meta">
											<span class="vs-scene-time">{clock(item.start)}</span>
											<span class="vs-scene-len">{sceneLength(item.duration)}</span>
										</span>
									</span>
								</button>
							{/each}
						</nav>

						<div
							bind:clientWidth={stageWidth}
							bind:clientHeight={stageHeight}
							class="vs-stage-col"
							data-nv-scroll
							data-nv-dot-canvas
						>
							{#if approveError}
								<div class="vs-banner-wrap">
									<StateBanner
										kind="error"
										title={approveError}
										actionLabel={m.studio_export_try_again()}
										onAction={() => void approve()}
									/>
								</div>
							{/if}

							{#if safeStageError}
								<div class="vs-stage-error">
									<div class="vs-error-box">
										<StateBanner
											kind="error"
											title={safeStageError}
											detail={m.studio_export_nothing_charged()}
											actionLabel={m.studio_export_try_again()}
											onAction={reloadFrame}
										/>
									</div>
								</div>
							{:else}
								<div class="vs-stage-stack">
								<div
									class="vs-desk-stage-shell"
									style={deskFrameWidth > 0
										? `width:${deskFrameWidth}px;height:${Math.round(deskFrameWidth / aspect)}px`
										: `width:100%;max-width:720px;aspect-ratio:${aspect}`}
								>
									{#key frameReloadKey}
										<iframe
											bind:this={frame}
											title={m.studio_video_frame({ title: projectName })}
											sandbox="allow-scripts"
											src={videoSrc(video.preview_token)}
											onload={handleFrameLoad}
											onerror={handleFrameError}
											class="vs-iframe"
										></iframe>
									{/key}
									{#if !frameLoaded}
										<div class="vs-stage-skel" aria-hidden="true">
											<Skeleton shape="card" width="100%" height="100%" />
										</div>
									{/if}
								</div>

								<div
									bind:clientHeight={belowHeight}
									class="vs-desk-below"
									style={deskColumnWidth > 0 ? `width:${deskColumnWidth}px` : 'width:100%;max-width:720px'}
								>
									<div class="vs-stage-dock">
										<div class="vs-controls-inner">
											<div class="vs-scrubber-wrap">
												<div class="vs-scrubber-track" aria-hidden="true">
													{#each parts as part, idx (idx)}
														<span
															data-part="scene"
															class="vs-seg"
															data-played={idx < activePartIndex ? 'true' : undefined}
															style={`flex-grow:${Math.max(1, part.duration)}`}
														>
															{#if idx === activePartIndex}
																<span
																	class="vs-seg-fill"
																	style={`transform:scaleX(${partProgress(part)})`}
																></span>
																<span
																	data-part="playhead"
																	class="vs-playhead"
																	style={`inset-inline-start:${partProgress(part) * 100}%`}
																></span>
															{/if}
														</span>
													{/each}
												</div>
												<input
													type="range"
													min="0"
													max={shown.duration}
													step="100"
													value={shown.time}
													aria-label={m.studio_scrubber()}
													aria-valuetext={m.studio_scrubber_value({
														time: clock(shown.time),
														length: clock(shown.duration),
													})}
													oninput={(event) => seek(Number(event.currentTarget.value))}
													class="vs-range"
												/>
											</div>

											<div class="vs-transport-row">
												<div class="vs-transport-group">
													{#if shown.playing}
														<button
															type="button"
															class="vs-ctl-btn vs-ctl-primary"
															aria-label={m.studio_pause()}
															onclick={() => send('pause')}
														>
															<Icon icon={Pause} size={15} />
														</button>
													{:else}
														<button
															type="button"
															class="vs-ctl-btn vs-ctl-primary"
															aria-label={m.studio_play()}
															onclick={() => send('play')}
														>
															<Icon icon={Play} size={15} />
														</button>
													{/if}
													<button
														type="button"
														class="vs-ctl-btn vs-ctl-muted"
														aria-label={m.studio_restart()}
														onclick={restart}
													>
														<Icon icon={RotateCcw} size={14} />
													</button>
													<span class="vs-time">{clock(shown.time)} / {clock(shown.duration)}</span>
												</div>

												<div class="vs-transport-group">
													<span class="vs-spec">{cleanMiddot(videoSpec(shown.width, shown.height, shown.fps))}</span>
													<button
														type="button"
														class="vs-ctl-btn vs-ctl-muted"
														aria-label={m.studio_pen_retry()}
														onclick={reloadFrame}
													>
														<Icon icon={RotateCw} size={14} />
													</button>
													<button
														type="button"
														class="vs-ctl-btn vs-ctl-muted"
														aria-label={m.studio_full_screen()}
														onclick={() => void frame?.requestFullscreen?.()}
													>
														<Icon icon={Maximize2} size={14} />
													</button>
												</div>
											</div>
										</div>

										{#if activeScene}
											<section
												aria-label={cleanMiddot(
													m.studio_scene_notes({
														number: String(current + 1),
														name: cleanMiddot(activeScene.name),
														length: sceneLength(activeScene.duration),
													}),
												)}
												class="vs-notes-section"
											>
												<h2 class="vs-notes-label">
													{cleanMiddot(
														m.studio_scene_notes({
															number: String(current + 1),
															name: cleanMiddot(activeScene.name),
															length: sceneLength(activeScene.duration),
														}),
													)}
												</h2>
												<p class="vs-notes-body" data-empty={!activeScene.notes ? 'true' : undefined}>
													{cleanMiddot(activeScene.notes || m.studio_scene_notes_none())}
												</p>
											</section>
										{/if}
									</div>
								</div>
								</div>
							{/if}
						</div>
					</div>
				{:else if safeStageError}
					<div class="vs-desk-body">
						<div class="vs-stage-col" data-nv-scroll>
							<div class="vs-stage-error">
								<div class="vs-error-box">
									<StateBanner
										kind="error"
										title={safeStageError}
										detail={m.studio_export_nothing_charged()}
										actionLabel={m.studio_export_try_again()}
										onAction={reloadFrame}
									/>
								</div>
							</div>
						</div>
					</div>
				{:else}
					<div class="vs-empty-center">
						<div role="status" class="vs-empty-card" data-testid="video-empty">
							<Mascot agent="sora" size={32} live mood={soraWorking ? 'thinking' : 'idle'} />
							<h2 class="vs-empty-title">{m.studio_video_empty_title()}</h2>
							<p class="vs-empty-body">{m.studio_video_empty_body()}</p>
						</div>
					</div>
				{/if}
			</section>

			{#if desktop}
				<aside aria-label={m.studio_sora_panel()} class="vs-sora-aside">
					<div class="vs-sora-head">
						<Mascot agent="sora" size={20} live mood={soraMood} />
						<span class="vs-sora-name">{m.studio_sora_panel()}</span>
					</div>
					<div class="vs-chat-body">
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
				<div class="vs-tablet-chat">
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

	{#if video}
		<Dialog
			bind:open={exportOpen}
			title={m.studio_export_title({ version: String(video.version) })}
			subtitle={shown ? videoSpec(shown.width, shown.height, shown.fps) : m.studio_export_kind_mp4()}
			size="sm"
		>
			{#if exportJob?.status === 'failed'}
				<StateBanner
					kind="error"
					title={m.studio_export_failed({ kind: m.studio_export_kind_mp4() })}
					detail={exportJob.error}
					actionLabel={m.studio_export_try_again()}
					onAction={() => void runExport()}
				/>
			{:else if exportJob}
				<ProgressBlock
					kind="task"
					agent="sora"
					title={exportJob.status === 'running'
						? m.studio_export_making({ kind: m.studio_export_kind_mp4() })
						: m.studio_export_ready({ kind: m.studio_export_kind_mp4() })}
					detail={exportJob.detail}
					status={exportJob.status}
					progress={exportJob.progress}
				/>
				{#if exportJob.status === 'done' && exportJob.file}
					<div class="vs-export-actions">
						<Button
							variant="primary"
							size="lg"
							width="full"
							onclick={() => exportJob?.file && saveFile(exportJob.file.blob, exportJob.file.name)}
						>
							<Icon icon={Download} size={15} />
							<span>{m.studio_export_download()}</span>
						</Button>
						<Button variant="secondary" size="lg" width="full" onclick={() => void runExport()}>
							<Icon icon={RotateCw} size={14} />
							<span>Export again</span>
						</Button>
					</div>
				{/if}
			{:else}
				<Button variant="primary" size="lg" width="full" onclick={() => void runExport()}>
					<Icon icon={Download} size={15} />
					<span>{m.studio_export_mp4()}</span>
				</Button>
			{/if}
		</Dialog>
	{/if}

	{#if toastItems.length > 0}
		<Toast items={toastItems} />
	{/if}
</div>

<style>
	.vs-root {
		display: flex;
		width: 100%;
		height: 100dvh;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.vs-desk-shell {
		display: flex;
		flex: 1;
		min-height: 0;
		width: 100%;
		overflow: hidden;
	}

	.vs-desk-main {
		display: flex;
		min-width: 0;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
	}

	.vs-desk-back {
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

	.vs-desk-back:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.vs-desk-back:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.vs-head-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.vs-h1 {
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

	.vs-sub {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		line-height: 1.3;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.vs-topbar-wrap {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
		width: 100%;
		background: var(--nv-bg);
	}

	.vs-banner-wrap {
		width: 100%;
		max-width: 720px;
		flex-shrink: 0;
	}

	.vs-desk-body {
		position: relative;
		z-index: 1;
		isolation: isolate;
		display: flex;
		flex: 1;
		min-height: 0;
		overflow: hidden;
	}

	.vs-rail {
		display: flex;
		width: 224px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 12px 8px;
		border-right: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	@media (max-width: 900px) {
		.vs-rail {
			width: 200px;
		}
	}

	.vs-rail-heading {
		margin: 0;
		padding: 4px 12px 8px;
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
	}

	.vs-scene-row {
		display: flex;
		width: 100%;
		min-height: 44px;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		text-align: left;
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

	.vs-scene-mobile {
		min-height: 44px;
		padding: 8px 12px;
	}

	.vs-scene-row:active {
		transform: scale(0.98);
	}

	.vs-scene-dot {
		width: 6px;
		height: 6px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.vs-scene-row[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	.vs-scene-row[data-active='true'] .vs-scene-dot {
		background: var(--nv-accent);
	}

	.vs-root:not([data-theme='light']) .vs-scene-row[data-active='true'] {
		background: var(--nv-elevated);
		border-color: var(--nv-border-strong);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	@media (hover: hover) and (pointer: fine) {
		.vs-scene-row:not([data-active='true']):hover {
			background: var(--nv-surface-hover);
		}
	}

	.vs-scene-main {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.vs-scene-meta {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.vs-scene-time,
	.vs-scene-len {
		flex-shrink: 0;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.vs-scene-row[data-active='true'] .vs-scene-time,
	.vs-scene-row[data-active='true'] .vs-scene-len {
		color: var(--nv-accent-text);
	}

	.vs-scene-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-control);
		font-weight: 500;
		color: var(--nv-text);
	}

	.vs-scene-row[data-active='true'] .vs-scene-name {
		font-weight: var(--nv-weight-medium, 500);
	}

	.vs-stage-col {
		display: flex;
		min-width: 0;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		align-items: center;
		gap: 16px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 24px;
	}

	.vs-stage-stack {
		display: flex;
		width: 100%;
		margin-block: auto;
		flex-direction: column;
		align-items: center;
		gap: 16px;
	}

	.vs-stage-error {
		display: flex;
		flex: 1;
		width: 100%;
		min-height: 0;
		align-items: center;
		justify-content: center;
	}

	.vs-desk-stage-shell {
		position: relative;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: var(--nv-r-xl);
		background: var(--nv-surface-2);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
		box-shadow: var(--nv-shadow-float);
	}

	.vs-iframe {
		display: block;
		width: 100%;
		height: 100%;
		border: 0;
		border-radius: inherit;
	}

	.vs-stage-skel {
		position: absolute;
		inset: 0;
		pointer-events: none;
	}

	.vs-desk-below {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 12px;
	}

	.vs-stage-dock {
		display: flex;
		width: 100%;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	.vs-controls-inner {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 16px;
	}

	.vs-controls-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 16px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.vs-scrubber-wrap {
		position: relative;
		display: flex;
		height: 24px;
		width: 100%;
		align-items: center;
		border-radius: var(--nv-r-xs);
	}

	.vs-scrubber-wrap:has(.vs-range:focus-visible) {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.vs-scrubber-track {
		display: flex;
		width: 100%;
		box-sizing: border-box;
		padding-inline: 4px;
		align-items: center;
		gap: 4px;
	}

	.vs-seg {
		position: relative;
		height: 4px;
		flex-basis: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.vs-seg[data-played='true'] {
		background: var(--nv-accent);
	}

	.vs-seg-fill {
		position: absolute;
		inset: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		transform-origin: left center;
	}

	.vs-playhead {
		position: absolute;
		top: 50%;
		width: 12px;
		height: 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text);
		border: 2px solid var(--nv-surface);
		transform: translate(-50%, -50%);
		pointer-events: none;
	}

	.vs-range {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}

	.vs-transport-row {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px 12px;
	}

	.vs-transport-group {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 4px;
	}

	.vs-ctl-btn {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.vs-ctl-primary {
		border-radius: var(--nv-r-pill);
		border-color: var(--nv-border);
		background: var(--nv-surface-2);
	}

	.vs-ctl-mobile {
		width: 44px;
		height: 44px;
		border-radius: var(--nv-r-md);
	}

	.vs-ctl-muted {
		color: var(--nv-text-2);
	}

	.vs-ctl-btn:active {
		transform: scale(0.95);
	}

	@media (hover: hover) and (pointer: fine) {
		.vs-ctl-btn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.vs-time {
		padding-inline-start: 4px;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
		color: var(--nv-text-2);
	}

	.vs-spec {
		padding-inline-end: 4px;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
		color: var(--nv-text-3);
	}

	.vs-notes-section {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
		padding: 12px 16px;
		border-top: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-rail) 60%, var(--nv-surface));
	}

	.vs-notes-card {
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

	.vs-notes-label {
		margin: 0;
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.vs-notes-body {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
		overflow-wrap: anywhere;
	}

	.vs-notes-body[data-empty='true'] {
		color: var(--nv-text-3);
	}

	.vs-sora-aside {
		display: flex;
		width: 340px;
		flex-shrink: 0;
		min-height: 0;
		flex-direction: column;
		border-left: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.vs-sora-head {
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding-inline: 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.vs-sora-name {
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.vs-chat-body {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
	}

	.vs-chat-body :global(.cv-v4-live-step .cv-v4-step-time),
	.vs-tablet-chat :global(.cv-v4-live-step .cv-v4-step-time) {
		display: none;
	}

	.vs-sora-idle {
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

	.vs-sora-idle-title {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
		text-wrap: balance;
	}

	.vs-sora-idle-body {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.vs-tablet-chat {
		display: flex;
		height: 62dvh;
		min-height: 360px;
		flex-direction: column;
		overflow: hidden;
	}

	.vs-empty-center {
		display: flex;
		flex: 1;
		min-height: 0;
		align-items: center;
		justify-content: center;
		padding: 24px 16px;
	}

	.vs-empty-card {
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

	.vs-empty-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
		text-wrap: balance;
	}

	.vs-empty-body {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.vs-error-box {
		width: 100%;
		max-width: 480px;
	}

	.vs-loading-stage {
		display: flex;
		width: 100%;
		max-width: 720px;
		flex-direction: column;
		align-items: center;
		gap: 16px;
	}

	.vs-skel-stage {
		width: 100%;
		aspect-ratio: 16 / 9;
		border-radius: var(--nv-r-md);
		overflow: hidden;
	}

	.vs-loading-meta {
		display: flex;
		align-items: center;
		gap: 12px;
		padding-top: 4px;
	}

	.vs-loading-copy {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.vs-mobile-shell {
		display: flex;
		flex: 1;
		min-height: 0;
		width: 100%;
		flex-direction: column;
		overflow: hidden;
	}

	.vs-back-link {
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

	.vs-back-link:active {
		transform: scale(0.97);
	}

	.vs-m-back-btn {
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

	.vs-m-back-btn:active {
		transform: scale(0.97);
	}

	.vs-sora-inline {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.vs-m-header {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 2px;
		padding: 8px 16px 12px;
	}

	.vs-m-title {
		margin: 0;
		font-size: 20px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.vs-m-sub {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.vs-m-alert {
		padding: 0 16px 12px;
		flex-shrink: 0;
	}

	.vs-m-scroll {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.vs-m-loading {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 0 16px 16px;
	}

	.vs-m-stage-pad {
		width: 100%;
		padding: 8px 16px 4px;
		box-sizing: border-box;
		flex-shrink: 0;
	}

	.vs-m-stage-shell {
		position: relative;
		isolation: isolate;
		width: 100%;
		max-width: calc(400px * var(--vs-aspect, 1.777778));
		aspect-ratio: var(--vs-aspect, 1.777778);
		margin-inline: auto;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
		box-shadow: 0 0 0 1px var(--nv-img-outline) inset;
	}

	.vs-m-controls {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		padding: 12px 16px 4px;
	}

	.vs-m-controls-card {
		padding: 8px 12px;
		gap: 8px;
	}

	.vs-transport-mobile {
		flex-wrap: nowrap;
		gap: 4px;
		overflow: hidden;
	}

	.vs-transport-mobile .vs-transport-group {
		gap: 2px;
	}

	@media (max-width: 359px) {
		.vs-m-controls {
			padding: 8px 12px 4px;
		}

		.vs-m-controls-card {
			padding: 8px;
		}

		.vs-transport-mobile .vs-ctl-mobile {
			width: 38px;
			height: 38px;
		}

		.vs-transport-mobile .vs-spec {
			display: none;
		}
	}

	.vs-m-scenes {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 4px;
		padding: 8px 16px;
	}

	.vs-m-notes-pad {
		padding: 8px 16px 16px;
		flex-shrink: 0;
	}

	.vs-m-dock {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 12px;
		padding: 12px 16px calc(12px + env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.vs-m-actions-pair {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		gap: 8px;
	}

	.vs-ask-bar {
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

	.vs-ask-bar:active {
		transform: scale(0.98);
	}

	.vs-ask-copy {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.vs-export-actions {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.vs-mobile-shell :global(textarea),
	.vs-mobile-shell :global(input:not([type='range'])) {
		font-size: 16px;
	}

	@media (max-width: 640px) {
		.vs-chat-body :global(textarea),
		.vs-tablet-chat :global(textarea) {
			font-size: 16px;
		}
	}
</style>
