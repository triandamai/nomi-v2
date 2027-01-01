<script lang="ts" module>
	import type { PreviewNote } from '$lib/projects/previewFrame';
	import type { PreviewFrames } from '$lib/projects/previewFrames.svelte';
	import type { PeerCursorTone, PeerCursorUnit } from '$lib/ui/blocks/PeerCursor.svelte';

	export type PreviewStageState = 'auto' | 'empty' | 'loading' | 'error' | 'populated';
	export type PreviewStageDevice = 'desktop' | 'phone';
	export type PreviewStageFrame = 'desktop' | 'tablet' | 'phone';

	export type PreviewStageCursor = {
		id: string;
		name: string;
		x: number;
		y: number;
		unit?: PeerCursorUnit;
		tone?: PeerCursorTone;
		active?: boolean;
	};

	export type PreviewLive = {
		frames: PreviewFrames;
		note: PreviewNote;
		picture: string | null;
		place: () => { scrollX: number; scrollY: number };
		onswap: () => void;
	};

	export type PreviewFollowSync = {
		scrollX?: number;
		scrollY?: number;
		path?: string;
		device?: PreviewStageDevice;
	};
</script>

<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import { ExternalLink, Laptop, Monitor, RotateCw, Smartphone, Sparkles, Tablet } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import PeerCursor from '$lib/ui/blocks/PeerCursor.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { typedPath } from '$lib/projects/previewFrame';
	import { latestLine, type SandboxPhase } from '$lib/projects/sandbox';

	type StatusTone = 'neutral' | 'accent' | 'warn' | 'danger';

	type Props = {
		title: string;
		frameUrl?: string | null;
		shownUrl?: string;
		openUrl?: string | null;
		liveLabel?: string;
		deployLabel?: string;
		statusLabel?: string;
		statusTone?: StatusTone;
		live?: PreviewLive | null;
		sandboxOn?: boolean;
		sandboxPhase?: SandboxPhase;
		creating?: boolean;
		sandboxLog?: string;
		error?: string | null;
		state?: PreviewStageState;
		device?: PreviewStageDevice;
		defaultFrame?: PreviewStageFrame;
		mobileLayout?: boolean;
		showAddressBar?: boolean;
		showDeviceSwitch?: boolean;
		reloadKey?: number;
		deviceLink?: string | null;
		cursors?: PreviewStageCursor[];
		followSync?: PreviewFollowSync | null;
		frame?: HTMLIFrameElement | null;
		emptyTitle?: string;
		emptyDetail?: string;
		emptyActionLabel?: string;
		path?: string;
		onNavigate?: (path: string) => void;
		onReload?: () => void;
		onRetry?: () => void;
		onAskToFix?: () => void;
		onUseDevice?: () => void;
		onFocusChat?: () => void;
		onDeviceChange?: (device: PreviewStageDevice) => void;
		onFrameChange?: (frame: PreviewStageFrame) => void;
		onPointerTrack?: (coords: { rx: number; ry: number }) => void;
		onPreviewMessage?: (data: unknown) => void;
		onFrameLoading?: () => void;
		onFrameLoaded?: () => void;
		overlay?: Snippet;
		class?: string;
	};

	let {
		title,
		frameUrl = null,
		shownUrl,
		openUrl = null,
		liveLabel,
		deployLabel,
		statusLabel,
		statusTone,
		live = null,
		sandboxOn = false,
		sandboxPhase = 'loading',
		creating = false,
		sandboxLog = '',
		error = null,
		state: stageState = 'auto',
		device = $bindable<PreviewStageDevice>('desktop'),
		defaultFrame,
		mobileLayout = false,
		showAddressBar = true,
		showDeviceSwitch = false,
		reloadKey = 0,
		deviceLink = null,
		cursors = [],
		followSync = null,
		frame = $bindable<HTMLIFrameElement | null>(null),
		emptyTitle,
		emptyDetail,
		emptyActionLabel,
		path = '/',
		onNavigate,
		onReload,
		onRetry,
		onAskToFix,
		onUseDevice,
		onFocusChat,
		onDeviceChange,
		onFrameChange,
		onPointerTrack,
		onPreviewMessage,
		onFrameLoading,
		onFrameLoaded,
		overlay,
		class: className = '',
	}: Props = $props();

	let frameLoaded = $state(false);
	let elements = $state<Record<string, HTMLIFrameElement | null>>({});
	const greeted = new Set<string>();
	const frontKey = $derived(live?.frames.front?.key ?? null);
	let scaledWidth = $state(334);
	let scaledHeight = $state(216);
	let tabletWrapWidth = $state(768);
	let tabletWrapHeight = $state(568);
	let tabletSelected = $state<boolean | null>(null);
	let deviceRadios = $state<HTMLButtonElement[]>([]);

	const desktopScale = $derived(Math.min(1, Math.max(0.15, scaledWidth / 1440)));
	const tabletScale = $derived(Math.min(1, Math.max(0.25, tabletWrapWidth / 768)));

	const activeFrame = $derived<PreviewStageFrame>(
		mobileLayout
			? device
			: device === 'phone'
				? 'phone'
				: (tabletSelected ?? defaultFrame === 'tablet')
					? 'tablet'
					: 'desktop',
	);

	const STALE_FILES_LABEL = /^(the project['’]s files|file proyek)$/i;

	function normalizeShownUrl(raw: string | null | undefined, isSandbox: boolean): string {
		const trimmed = raw?.trim();
		if (!trimmed || STALE_FILES_LABEL.test(trimmed)) {
			return isSandbox ? 'Local preview' : 'index.html';
		}
		return trimmed;
	}

	function safeExternalUrl(raw: string | null | undefined): string | null {
		if (!raw) return null;
		try {
			const parsed = new URL(raw);
			return parsed.protocol === 'https:' || parsed.protocol === 'http:' ? parsed.href : null;
		} catch {
			return null;
		}
	}

	function sanitizeHumanError(raw: string | null | undefined, fallback: string): string {
		if (!raw) return fallback;
		const trimmed = raw.trim();
		if (!trimmed) return fallback;
		if (
			/\b[45]\d{2}\b/.test(trimmed) ||
			/\bERR_[A-Z0-9_]+\b/.test(trimmed) ||
			/\bE[A-Z]{4,}\b/.test(trimmed) ||
			/\b[a-z]+_[a-z_]+\b/i.test(trimmed) ||
			/\b\w*Error:/.test(trimmed) ||
			/\bat\s+\S+\s*\(/.test(trimmed) ||
			/node:[a-z]+/i.test(trimmed)
		) {
			return fallback;
		}
		return trimmed;
	}

	const safeOpenUrl = $derived(safeExternalUrl(openUrl));

	const effectiveState = $derived<Exclude<PreviewStageState, 'auto'>>(
		stageState !== 'auto'
			? stageState
			: frameUrl
				? 'populated'
				: sandboxOn && (sandboxPhase === 'failed' || sandboxPhase === 'stopped')
					? 'error'
					: sandboxOn
						? 'loading'
						: error
							? 'error'
							: 'empty',
	);

	const resolvedStatus = $derived.by<{ label: string; tone: StatusTone }>(() => {
		if (statusLabel) {
			return { label: statusLabel, tone: statusTone ?? 'neutral' };
		}
		if (live && sandboxPhase !== 'failed') {
			if (live.note === 'starter') return { label: m.preview_starter_short(), tone: 'neutral' };
			if (live.note === 'updating') return { label: m.preview_updating(), tone: 'warn' };
			if (live.note === 'asleep') return { label: sandboxPhase === 'stopped' ? m.preview_asleep() : m.preview_waking(), tone: 'neutral' };
			return frontKey ? { label: m.preview_running(), tone: 'accent' } : { label: m.preview_starting(), tone: 'warn' };
		}
		if (liveLabel) {
			return { label: liveLabel === 'live' ? 'Live' : liveLabel, tone: 'accent' };
		}
		if (sandboxOn) {
			if (sandboxPhase === 'running') return { label: 'Sandbox running', tone: 'accent' };
			if (sandboxPhase === 'failed') return { label: 'Needs attention', tone: 'danger' };
			if (sandboxPhase === 'stopped') return { label: 'Stopped', tone: 'neutral' };
			if (sandboxPhase === 'building') return { label: 'Building…', tone: 'warn' };
			if (sandboxPhase === 'waking') return { label: creating ? m.sandbox_creating_title() : 'Waking up…', tone: 'warn' };
			return { label: 'Starting…', tone: 'warn' };
		}
		if (effectiveState === 'error') return { label: 'Needs attention', tone: 'danger' };
		if (effectiveState === 'loading') return { label: 'Starting…', tone: 'warn' };
		if (effectiveState === 'populated') return { label: m.workspace_preview(), tone: 'neutral' };
		return { label: 'Idle', tone: 'neutral' };
	});

	const resolvedShownUrl = $derived(normalizeShownUrl(shownUrl, sandboxOn));

	const canNavigate = $derived(Boolean(onNavigate) && effectiveState === 'populated');
	const publishedHost = $derived(safeOpenUrl ? resolvedShownUrl : null);
	let draft = $state<string | null>(null);

	function openTyped(event: SubmitEvent) {
		event.preventDefault();
		const next = typedPath(draft ?? path);
		(document.activeElement as HTMLElement | null)?.blur();
		draft = null;
		onNavigate?.(next);
	}

	function handleAddressKeydown(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
		if (event.key !== 'Escape') return;
		event.stopPropagation();
		draft = null;
		event.currentTarget.blur();
	}

	const loadingHeading = $derived(
		sandboxPhase === 'waking' ? (creating ? m.sandbox_creating_title() : m.sandbox_waking_title()) : live ? (sandboxPhase === 'starting' ? m.preview_starting() : m.preview_place()) : sandboxPhase === 'building'
			? m.sandbox_building_title()
			: sandboxPhase === 'starting'
				? m.sandbox_starting_title()
				: m.sandbox_loading_title(),
	);

	const loadingDetail = $derived(
		live ? m.preview_soon() : sandboxPhase === 'building'
			? m.sandbox_building_body()
			: sandboxPhase === 'starting'
				? m.sandbox_starting_body()
				: creating
					? m.sandbox_creating_body()
					: m.sandbox_waking_body(),
	);

	const progressLine = $derived(
		!live && (sandboxPhase === 'waking' || sandboxPhase === 'starting') ? latestLine(sandboxLog) : null,
	);

	const errorHeading = $derived(
		sandboxOn
			? sandboxPhase === 'stopped'
				? m.sandbox_stopped_title()
				: m.sandbox_failed_title()
			: 'Preview couldn’t load',
	);

	const errorFallbackDetail = $derived(
		sandboxOn
			? sandboxPhase === 'stopped'
				? m.sandbox_stopped_body()
				: m.sandbox_failed_body()
			: 'The preview didn’t respond. Reload to try again.',
	);

	const errorDetail = $derived(sanitizeHumanError(error, errorFallbackDetail));

	const retryAction = $derived(onRetry ?? onReload);
	const retryLabel = $derived(onRetry ? m.sandbox_start_again() : 'Try again');

	type DeviceOption = {
		value: PreviewStageFrame;
		label: () => string;
		icon: typeof Smartphone;
	};

	const desktopDeviceOptions: readonly DeviceOption[] = [
		{ value: 'desktop', label: () => m.workspace_desktop(), icon: Monitor },
		{ value: 'tablet', label: () => 'Tablet', icon: Tablet },
		{ value: 'phone', label: () => m.workspace_phone(), icon: Smartphone },
	];

	const mobileDeviceOptions: readonly DeviceOption[] = [
		{ value: 'desktop', label: () => m.workspace_desktop(), icon: Monitor },
		{ value: 'phone', label: () => m.workspace_phone(), icon: Smartphone },
	];

	const deviceOptions = $derived(mobileLayout ? mobileDeviceOptions : desktopDeviceOptions);

	let prevDevice: PreviewStageDevice | null = null;
	$effect(() => {
		const current = device;
		if (prevDevice !== null && current === 'phone' && prevDevice !== 'phone') {
			tabletSelected = false;
		}
		prevDevice = current;
	});

	$effect(() => {
		if (live) return;
		void frameUrl;
		void reloadKey;
		void activeFrame;
		frameLoaded = false;
		untrack(() => onFrameLoading?.());
	});

	$effect(() => {
		const sync = followSync;
		const win = frame?.contentWindow;
		if (!sync || !win) return;
		win.postMessage(
			{
				type: 'nomi:preview-sync',
				scrollX: sync.device === 'phone' ? 0 : (sync.scrollX ?? 0),
				scrollY: sync.scrollY ?? 0,
				path: sync.path ?? '/',
			},
			'*',
		);
	});

	$effect(() => {
		void activeFrame;
		if (!live || !frontKey) return;
		frame = elements[frontKey] ?? null;
		untrack(() => (greeted.has(frontKey) ? live.onswap() : onFrameLoading?.()));
	});

	function hearBehind(event: MessageEvent) {
		const behind = live?.frames.back;
		const window = behind && elements[behind.key]?.contentWindow;
		if (!live || !behind || !window || event.source !== window || (event.data as { type?: unknown } | null)?.type !== 'nomi:canvas-ready') return;
		window.postMessage({ type: 'nomi:preview-sync', ...live.place() }, '*');
		greeted.add(behind.key);
		live.frames.ready(behind.key);
	}

	function handleWindowMessage(event: MessageEvent) {
		hearBehind(event);
		if (!frame || event.source !== frame.contentWindow) return;
		if (frontKey && (event.data as { type?: unknown } | null)?.type === 'nomi:canvas-ready') live?.frames.ready(frontKey);
		onPreviewMessage?.(event.data);
	}

	function handleFrameLoad(key: string) {
		live?.frames.loaded(key);
		if (key === frontKey) handleLoad();
	}

	function handleLoad() {
		frameLoaded = true;
		onFrameLoaded?.();
	}

	function selectFrame(next: PreviewStageFrame, focus = false) {
		if (next === 'tablet') {
			tabletSelected = true;
			device = 'desktop';
			onDeviceChange?.('desktop');
		} else {
			tabletSelected = false;
			device = next;
			onDeviceChange?.(next);
		}
		onFrameChange?.(next);
		if (focus) {
			const idx = deviceOptions.findIndex((item) => item.value === next);
			deviceRadios[idx]?.focus();
		}
	}

	function handleDeviceKeyDown(event: KeyboardEvent) {
		const dir =
			event.key === 'ArrowRight' || event.key === 'ArrowDown'
				? 1
				: event.key === 'ArrowLeft' || event.key === 'ArrowUp'
					? -1
					: 0;
		if (!dir) return;
		event.preventDefault();
		const opts = deviceOptions;
		const focusedIdx = deviceRadios.findIndex((el) => el === event.target);
		const currentIdx =
			focusedIdx >= 0
				? focusedIdx
				: Math.max(
						0,
						opts.findIndex((item) => item.value === activeFrame),
					);
		const nextIdx = (currentIdx + dir + opts.length) % opts.length;
		selectFrame(opts[nextIdx].value, true);
	}

	function pointerTrack(node: HTMLElement) {
		const onMove = (event: PointerEvent) => {
			if (!onPointerTrack) return;
			const box = node.getBoundingClientRect();
			const rx = Math.min(1, Math.max(0, (event.clientX - box.left) / Math.max(1, box.width)));
			const ry = Math.min(1, Math.max(0, (event.clientY - box.top) / Math.max(1, box.height)));
			onPointerTrack({ rx, ry });
		};
		node.addEventListener('pointermove', onMove);
		return {
			destroy() {
				node.removeEventListener('pointermove', onMove);
			},
		};
	}

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}
</script>

<svelte:window onmessage={handleWindowMessage} />

{#snippet app(look: string, style?: string)}
	{#if live}
		<div class="pvs-stack">
			{#each live.frames.shown as one (one.key)}
				{@const behind = one.key !== frontKey}
				<iframe
					bind:this={elements[one.key]}
					name="nomi-hold"
					src={one.url}
					{title}
					class={look}
					{style}
					data-behind={behind ? '' : undefined}
					inert={behind}
					aria-hidden={behind ? 'true' : undefined}
					onload={() => handleFrameLoad(one.key)}
				></iframe>
			{/each}
		</div>
		{#if live.note === 'starter'}
			<p class="pvs-starter" role="status">{m.preview_starter()}</p>
		{/if}
	{:else}
		{#key reloadKey}
			<iframe bind:this={frame} src={frameUrl} {title} class={look} {style} onload={handleLoad}></iframe>
		{/key}
	{/if}
	{@render overlay?.()}
{/snippet}

{#snippet notch()}
	<div class="pvs-device-notch" data-device-notch="" aria-hidden="true">
		<span class="pvs-device-pill"></span>
	</div>
{/snippet}

{#snippet waiting()}
	{#if !frameLoaded}
		<p class="pvs-frame-loading" aria-live="polite">{m.pb_preview_loading()}</p>
	{/if}
{/snippet}

<div class={`pvs-root ${className}`.trim()} data-mobile-layout={mobileLayout ? 'true' : undefined}>
	{#if showAddressBar}
		<div class="pvs-bar">
			{#if onReload || effectiveState === 'populated'}
				<button
					type="button"
					class="pvs-icon-btn pvs-reload-btn"
					aria-label={m.workspace_reload()}
					onclick={() => onReload?.()}
				>
					<Icon icon={RotateCw} size={13} />
				</button>
			{/if}

			<div class="pvs-url-pill" title={resolvedShownUrl}>
				{#if canNavigate}
					{#if publishedHost}
						<span class="pvs-url-text pvs-url-host">{publishedHost}</span>
					{/if}
					<form class="pvs-path-form" onsubmit={openTyped}>
						<input
							class="pvs-path"
							type="text"
							inputmode="url"
							enterkeyhint="go"
							autocapitalize="off"
							autocomplete="off"
							spellcheck="false"
							aria-label={m.preview_page_address()}
							value={draft ?? path}
							oninput={(event) => (draft = event.currentTarget.value)}
							onfocus={(event) => event.currentTarget.select()}
							onblur={() => (draft = null)}
							onkeydown={handleAddressKeydown}
						/>
					</form>
				{:else}
					<span class="pvs-url-text">{resolvedShownUrl}</span>
				{/if}
				{#if deployLabel}
					<span class="pvs-deploy">{deployLabel}</span>
				{/if}
				{#if safeOpenUrl}
					<a
						href={safeOpenUrl}
						target="_blank"
						rel="noopener noreferrer"
						class="pvs-icon-btn pvs-url-open"
						aria-label={m.workspace_open_tab()}
					>
						<Icon icon={ExternalLink} size={12} />
					</a>
				{/if}
			</div>

			<div class="pvs-bar-actions">
				<span class="pvs-status" data-sandbox-status="" data-tone={resolvedStatus.tone}>
					<span class="pvs-sb-dot" aria-hidden="true"></span>
					<span class="pvs-sb-label">{resolvedStatus.label}</span>
				</span>

				{#if showDeviceSwitch}
					<div
						role="radiogroup"
						aria-label={m.workspace_device()}
						tabindex="-1"
						class="pvs-device-group"
						onkeydown={handleDeviceKeyDown}
					>
						{#each deviceOptions as option, idx (option.value)}
							{@const checked = option.value === activeFrame}
							<button
								bind:this={deviceRadios[idx]}
								type="button"
								role="radio"
								aria-checked={checked}
								aria-label={option.label()}
								tabindex={checked ? 0 : -1}
								class="pvs-device-btn"
								data-active={checked ? 'true' : undefined}
								onclick={() => selectFrame(option.value)}
							>
								<Icon icon={option.icon} size={14} />
							</button>
						{/each}
					</div>
				{/if}
			</div>
		</div>
	{/if}

	<div class="pvs-stage" data-state={effectiveState} data-nv-dot-canvas="" use:pointerTrack>
		{#if cursors.length > 0}
			<div class="pvs-cursors" data-peer-cursor-host="">
				{#each cursors as cursor (cursor.id)}
					<PeerCursor
						name={cursor.name}
						x={cursor.x}
						y={cursor.y}
						unit={cursor.unit ?? 'percent'}
						tone={cursor.tone ?? 'teal'}
						active={cursor.active ?? true}
					/>
				{/each}
			</div>
		{/if}

		{#if effectiveState === 'populated' && frameUrl}
			{#if mobileLayout && device === 'desktop'}
				<div class="pvs-mobile-desktop-wrap">
					<div class="pvs-desktop-card" data-device-frame="desktop">
						<div bind:clientWidth={scaledWidth} bind:clientHeight={scaledHeight} class="pvs-desktop-card-inner">
							{@render app('pvs-scaled-frame', `width: 1440px; height: ${scaledHeight / desktopScale}px; transform: scale(${desktopScale})`)}
							{@render waiting()}
						</div>
					</div>
					<p class="pvs-desktop-note">{m.pb_desktop_note()}</p>
				</div>
			{:else if mobileLayout}
				<div class="pvs-mobile-phone-wrap">
					<div class="pvs-mobile-frame" data-device-frame="phone">
						{@render app('pvs-full-frame')}
						{@render waiting()}
					</div>
				</div>
			{:else if activeFrame === 'tablet'}
				<div class="pvs-tablet-stage">
					<div class="pvs-tablet-shell" data-tablet-frame="" data-device-frame="tablet">
						{@render notch()}
						<div bind:clientWidth={tabletWrapWidth} bind:clientHeight={tabletWrapHeight} class="pvs-viewport">
							{@render app(
								tabletScale < 1 ? 'pvs-scaled-frame' : 'pvs-full-frame',
								tabletScale < 1 ? `width: 768px; height: ${Math.max(1, tabletWrapHeight) / tabletScale}px; transform: scale(${tabletScale})` : undefined,
							)}
						</div>
					</div>
				</div>
			{:else if activeFrame === 'phone'}
				<div class="pvs-phone-stage">
					<div class="pvs-phone-shell" data-phone-frame="" data-device-frame="phone">
						{@render notch()}
						<div class="pvs-viewport">{@render app('pvs-full-frame')}</div>
					</div>
				</div>
			{:else}
				<div class="pvs-desk-stage">
					<div class="pvs-desk-frame" data-device-frame="desktop">{@render app('pvs-full-frame')}</div>
				</div>
			{/if}
		{:else if live?.picture && live.note === 'asleep'}
			<button type="button" class="pvs-asleep" disabled={sandboxPhase !== 'stopped'} onclick={() => retryAction?.()}>
				<img src={live.picture} alt="" />
				<span class="pvs-asleep-word" aria-live="polite">{sandboxPhase === 'stopped' ? m.preview_wake() : m.preview_waking()}</span>
			</button>
		{:else if effectiveState === 'loading'}
			<div class="pvs-state-scroll" data-nv-scroll use:keyboardScroll>
				<div class="pvs-state-card" role="status" aria-live="polite">
					<div class="pvs-state-head">
						<Mascot agent="koda" size={32} live mood="thinking" />
						<div class="pvs-state-copy">
							<h3 class="pvs-state-title">{loadingHeading}</h3>
							<p class="pvs-state-detail">{loadingDetail}</p>
						</div>
					</div>
					{#if progressLine}
						<p class="pvs-progress-line">{progressLine}</p>
					{/if}
					<div class="pvs-skel-preview" aria-hidden="true">
						<Skeleton shape="line" width="42%" height="14px" />
						<div class="pvs-skel-grid">
							<Skeleton shape="card" height="84px" />
							<Skeleton shape="card" height="84px" />
						</div>
						<Skeleton shape="line" width="78%" height="12px" />
					</div>
				</div>
			</div>
		{:else if effectiveState === 'error'}
			<div class="pvs-state-scroll" data-nv-scroll use:keyboardScroll>
				<div class="pvs-state-card" data-state="error">
					<StateBanner kind="error" title={errorHeading} detail={errorDetail} />
					<div class="pvs-error-actions" data-count={(onAskToFix ? 1 : 0) + (retryAction ? 1 : 0)}>
						{#if retryAction}
							<Button variant="secondary" size="sm" onclick={retryAction}>
								<Icon icon={RotateCw} size={13} />
								<span>{retryLabel}</span>
							</Button>
						{/if}
						{#if onAskToFix}
							<Button variant="primary" size="sm" onclick={onAskToFix}>
								<Icon icon={Sparkles} size={13} />
								<span>{m.projects_action_fix()}</span>
							</Button>
						{/if}
					</div>
					{#if deviceLink}
						<div class="pvs-device-fallback">
							<a
								href={deviceLink}
								data-sveltekit-reload
								class="pvs-device-link"
								onclick={() => onUseDevice?.()}
							>
								<Icon icon={Laptop} size={15} />
								<span>{m.device_use()}</span>
							</a>
							<p class="pvs-device-note">{m.device_use_note()}</p>
						</div>
					{/if}
				</div>
			</div>
		{:else}
			<div class="pvs-state-scroll" data-nv-scroll use:keyboardScroll>
				<div class="pvs-state-card pvs-empty-card">
					<Mascot agent="koda" size={32} live mood="idle" />
					<h3 class="pvs-state-title">{emptyTitle ?? m.workspace_nothing_title()}</h3>
					<p class="pvs-state-detail">{emptyDetail ?? m.workspace_nothing_body()}</p>
					{#if onFocusChat}
						<div class="pvs-empty-action">
							<Button variant="primary" size="sm" onclick={onFocusChat}>
								<span>{emptyActionLabel ?? m.workspace_chat()}</span>
							</Button>
						</div>
					{/if}
					{#if deviceLink}
						<div class="pvs-device-fallback">
							<a
								href={deviceLink}
								data-sveltekit-reload
								class="pvs-device-link"
								onclick={() => onUseDevice?.()}
							>
								<Icon icon={Laptop} size={15} />
								<span>{m.device_use()}</span>
							</a>
							<p class="pvs-device-note">{m.device_use_note()}</p>
						</div>
					{/if}
				</div>
			</div>
		{/if}
	</div>
</div>

<style>
	.pvs-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.pvs-bar {
		display: flex;
		height: 40px;
		min-height: 40px;
		flex-shrink: 0;
		align-items: center;
		gap: 12px;
		padding: 0 16px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 90%, transparent);
		backdrop-filter: blur(10px);
		min-width: 0;
	}

	.pvs-status {
		display: inline-flex;
		min-width: 0;
		max-width: 100%;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		overflow: hidden;
		font-size: 11.5px;
		color: var(--nv-text-2);
		white-space: nowrap;
	}

	.pvs-sb-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text-3);
	}

	.pvs-status[data-tone='accent'] .pvs-sb-dot {
		background: var(--nv-accent);
	}

	.pvs-status[data-tone='warn'] .pvs-sb-dot {
		background: var(--nv-warn);
	}

	.pvs-status[data-tone='danger'] .pvs-sb-dot {
		background: var(--nv-danger);
	}

	.pvs-sb-label {
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.pvs-url-pill {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 8px;
		height: 28px;
		padding: 0 12px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-family: inherit;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.pvs-url-text {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pvs-url-host {
		flex: 0 1 auto;
		max-width: 50%;
		margin-inline-end: -8px;
		color: var(--nv-text-3);
	}

	.pvs-path-form {
		display: flex;
		min-width: 0;
		flex: 1;
		align-self: stretch;
	}

	.pvs-path {
		width: 100%;
		min-width: 0;
		height: 100%;
		padding: 0;
		border: 0;
		outline: none;
		background: transparent;
		font: inherit;
		color: var(--nv-text);
		text-overflow: ellipsis;
	}

	.pvs-url-pill .pvs-path-form .pvs-path:focus-visible {
		outline: none;
		box-shadow: none;
	}

	.pvs-url-pill:has(.pvs-path:focus-visible) {
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.pvs-deploy {
		flex-shrink: 0;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.pvs-bar-actions {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.pvs-icon-btn {
		position: relative;
		display: inline-flex;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		text-decoration: none;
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

	.pvs-url-open {
		width: 24px;
		height: 24px;
		margin-inline-end: -8px;
		border-radius: var(--nv-r-xs);
	}

	.pvs-icon-btn:not(:disabled):active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.pvs-icon-btn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.pvs-device-group {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 4px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.pvs-device-btn {
		position: relative;
		display: inline-flex;
		width: 28px;
		height: 28px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-xs);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.pvs-device-btn::after {
		position: absolute;
		inset: -4px;
		content: '';
	}

	.pvs-device-btn[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.pvs-stage {
		position: relative;
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
		background-color: var(--nv-bg);
		background-image: radial-gradient(circle, var(--nv-border) 1px, transparent 1px);
		background-size: 20px 20px;
	}

	.pvs-cursors {
		position: absolute;
		inset: 0;
		z-index: 10;
		overflow: clip;
		pointer-events: none;
	}

	.pvs-desk-stage {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		padding: 0;
	}

	.pvs-desk-frame {
		position: relative;
		display: flex;
		width: 100%;
		max-width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
		overflow: hidden;
		border-radius: 0;
		border: 0;
		outline: none;
		background: var(--nv-bg);
		box-shadow: none;
	}

	.pvs-tablet-stage {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		align-items: flex-start;
		justify-content: center;
		overflow-y: auto;
		overflow-x: hidden;
		padding: 20px;
	}

	.pvs-tablet-shell {
		display: flex;
		width: min(768px, 100%);
		max-width: 100%;
		height: min(1024px, 100%);
		min-height: min(420px, 100%);
		flex-shrink: 0;
		flex-direction: column;
		overflow: hidden;
		border-radius: 22px;
		border: 1px solid var(--nv-border-strong);
		outline: none;
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-float);
	}

	.pvs-viewport {
		position: relative;
		width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
		overflow: hidden;
		background: var(--nv-surface);
	}

	.pvs-phone-stage {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		align-items: flex-start;
		justify-content: center;
		overflow-y: auto;
		overflow-x: hidden;
		padding: 20px 16px;
	}

	.pvs-phone-shell {
		display: flex;
		width: min(390px, 100%);
		max-width: 100%;
		height: min(740px, 100%);
		min-height: min(520px, 100%);
		flex-shrink: 0;
		flex-direction: column;
		overflow: hidden;
		border-radius: 30px;
		border: 1px solid var(--nv-border-strong);
		outline: none;
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-float);
	}

	.pvs-device-notch {
		display: flex;
		height: 22px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		background: var(--nv-surface);
	}

	.pvs-device-pill {
		width: 56px;
		height: 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.pvs-full-frame {
		display: block;
		width: 100%;
		height: 100%;
		min-height: 0;
		flex: 1;
		border: 0;
		background: var(--nv-surface);
	}

	.pvs-mobile-phone-wrap {
		position: relative;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		width: 100%;
		padding: 0;
		overflow: hidden;
	}

	.pvs-mobile-frame {
		position: relative;
		display: block;
		width: 100%;
		max-width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
		overflow: hidden;
		border-radius: 0;
		border: 0;
		outline: none;
		background: var(--nv-surface);
		box-shadow: none;
	}

	.pvs-mobile-frame .pvs-full-frame {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		min-width: 100%;
		max-width: 100%;
	}

	.pvs-mobile-desktop-wrap {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		overflow-y: auto;
		overflow-x: hidden;
		padding: 12px 12px 80px;
	}

	.pvs-desktop-card {
		position: relative;
		box-sizing: border-box;
		height: 240px;
		width: 100%;
		max-width: 100%;
		flex-shrink: 0;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		outline: none;
		background: var(--nv-surface);
		padding: 4px;
		box-shadow: var(--nv-shadow-card);
	}

	.pvs-desktop-card-inner {
		position: relative;
		width: 100%;
		height: 100%;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
	}

	.pvs-stack {
		position: relative;
		width: 100%;
		height: 100%;
		min-height: 0;
		flex: 1;
		overflow: hidden;
	}

	.pvs-stack iframe {
		position: absolute;
		inset: 0 auto auto 0;
	}

	.pvs-stack iframe[data-behind] {
		opacity: 0;
		pointer-events: none;
	}

	.pvs-starter {
		position: absolute;
		inset-block-start: 12px;
		inset-inline: 12px;
		z-index: 1;
		width: fit-content;
		max-width: calc(100% - 24px);
		margin: 0 auto;
		padding: 6px 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text-1);
		font-size: 12px;
		line-height: 18px;
		text-align: center;
		text-wrap: balance;
		pointer-events: none;
	}

	.pvs-asleep {
		position: relative;
		display: flex;
		min-height: 0;
		width: 100%;
		flex: 1;
		align-items: flex-start;
		justify-content: center;
		overflow: hidden;
		padding: 0;
		border: 0;
		background: var(--nv-surface);
		cursor: pointer;
	}

	.pvs-asleep:disabled {
		cursor: default;
	}

	.pvs-asleep:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.pvs-asleep img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top;
		opacity: 0.45;
	}

	.pvs-asleep-word {
		position: absolute;
		inset-block-start: 50%;
		padding: 10px 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text-1);
		font-size: 14px;
		font-weight: 500;
		transform: translateY(-50%);
	}

	.pvs-scaled-frame {
		display: block;
		transform-origin: top left;
		border: 0;
		background: var(--nv-surface);
	}

	.pvs-desktop-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		text-align: center;
	}

	.pvs-frame-loading {
		position: absolute;
		inset-inline: 0;
		top: 24px;
		margin: 0;
		text-align: center;
		font-size: var(--nv-text-control);
		color: var(--nv-text-3);
		pointer-events: none;
	}

	.pvs-state-scroll {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		padding: 20px 16px;
	}

	.pvs-state-card {
		container-type: inline-size;
		display: flex;
		width: 100%;
		max-width: 480px;
		margin: auto;
		flex-direction: column;
		gap: 16px;
		padding: 20px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.pvs-empty-card {
		align-items: center;
		text-align: center;
	}

	.pvs-state-head {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		min-width: 0;
	}

	.pvs-state-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 4px;
	}

	.pvs-state-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.pvs-state-detail {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
		overflow-wrap: anywhere;
	}

	.pvs-progress-line {
		margin: 0;
		padding: 8px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pvs-skel-preview {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.pvs-skel-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}

	.pvs-error-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.pvs-empty-action {
		display: flex;
		justify-content: center;
	}

	.pvs-device-fallback {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		width: 100%;
		padding-top: 4px;
	}

	.pvs-empty-card .pvs-device-fallback {
		align-items: center;
	}

	.pvs-device-link {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		min-height: 36px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: 600;
		text-decoration: none;
		box-shadow: var(--nv-specular);
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pvs-device-link:active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.pvs-device-link:hover {
			background: var(--nv-surface-hover);
		}
	}

	.pvs-device-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	@container (max-width: 540px) {
		.pvs-tablet-stage,
		.pvs-phone-stage {
			padding: 12px;
		}

		.pvs-tablet-shell {
			border-radius: 16px;
			min-height: min(360px, 100%);
		}

		.pvs-phone-shell {
			border-radius: 24px;
			min-height: min(460px, 100%);
		}
	}

	@container (max-width: 440px) {
		.pvs-tablet-stage,
		.pvs-phone-stage {
			padding: 12px;
		}

		.pvs-url-pill {
			padding: 0 4px 0 12px;
		}

		.pvs-url-open {
			margin-inline-end: 0;
			border-radius: var(--nv-r-xs);
		}

		.pvs-state-card {
			padding: 16px;
		}

		.pvs-error-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			width: 100%;
		}

		.pvs-error-actions :global(.nv-btn),
		.pvs-empty-action :global(.nv-btn) {
			min-width: 0;
			width: 100%;
			padding-inline: 12px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
			white-space: normal;
			line-height: 1.25;
			text-align: center;
		}

		.pvs-empty-action {
			width: 100%;
		}

		.pvs-device-link {
			width: 100%;
			border-radius: var(--nv-r-md);
		}
	}

	@container (max-width: 390px) {
		.pvs-bar {
			height: auto;
			min-height: 40px;
			flex-wrap: wrap;
			padding: 8px 12px;
			gap: 8px;
		}

		.pvs-url-pill {
			flex: 1 1 0%;
			min-width: 0;
			height: auto;
			min-height: 36px;
		}

		.pvs-bar-actions {
			flex: 1 0 100%;
			justify-content: space-between;
			gap: 8px;
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.pvs-bar {
			height: auto;
			min-height: 56px;
			padding: 8px 12px;
			gap: 8px;
		}

		.pvs-device-group {
			padding: 2px;
			gap: 2px;
		}

		.pvs-url-pill {
			min-height: 40px;
		}

		.pvs-url-host {
			display: none;
		}

		.pvs-path {
			min-height: 38px;
			font-size: 16px;
		}

		.pvs-icon-btn {
			width: 40px;
			height: 40px;
			min-width: 40px;
			min-height: 40px;
			border-radius: var(--nv-r-md);
		}

		.pvs-url-open {
			border-radius: var(--nv-r-xs);
		}

		.pvs-reload-btn {
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text-2);
		}

		.pvs-device-btn {
			width: 40px;
			height: 40px;
			min-width: 40px;
			min-height: 40px;
			border-radius: var(--nv-r-sm);
		}

		.pvs-device-btn::after {
			inset: 0;
		}

		.pvs-error-actions :global(.nv-btn),
		.pvs-empty-action :global(.nv-btn),
		.pvs-device-link {
			min-height: 44px;
		}
	}

	.pvs-root[data-mobile-layout='true'] .pvs-bar {
		flex-wrap: nowrap;
	}

	.pvs-root[data-mobile-layout='true'] .pvs-bar-actions {
		position: relative;
		flex: 0 0 auto;
	}

	.pvs-root[data-mobile-layout='true'] .pvs-device-group {
		padding: 2px;
	}

	.pvs-root[data-mobile-layout='true'] .pvs-status {
		position: absolute;
		width: 1px;
		height: 1px;
		clip-path: inset(50%);
	}

	@container (max-width: 360px) {
		.pvs-bar {
			padding: 8px;
			gap: 4px;
		}

		.pvs-device-group {
			padding: 4px;
			gap: 2px;
		}

		.pvs-url-pill {
			min-height: 38px;
		}

		.pvs-icon-btn,
		.pvs-device-btn {
			width: 38px;
			height: 38px;
			min-width: 38px;
			min-height: 38px;
		}
	}
</style>
