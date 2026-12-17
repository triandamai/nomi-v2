<script lang="ts">
	import { ExternalLink, Play, RotateCw, TriangleAlert, WifiOff } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import type { LaunchVideo } from '$lib/waitlist/video';
	import AuraStage from './AuraStage.svelte';

	type StageState = 'idle' | 'loading' | 'playing' | 'error';
	type ErrorReason = 'failed' | 'offline';

	type Props = {
		video: LaunchVideo | null;
		onPlay?: () => void;
	};

	let { video, onPlay }: Props = $props();

	let stage = $state<StageState>('idle');
	let errorReason = $state<ErrorReason>('failed');
	let attempt = $state(0);
	let playedOnce = $state(false);
	let videoEl = $state<HTMLVideoElement | undefined>(undefined);

	const locale = $derived(getLocale() === 'en' ? 'en' : 'id');
	const hasPoster = $derived(Boolean(video?.poster));
	const effectiveState = $derived(video ? stage : 'empty');
	const activeMedia = $derived(effectiveState === 'loading' || effectiveState === 'playing');
	const isCardLayout = $derived(
		effectiveState === 'empty' || effectiveState === 'error' || (effectiveState === 'idle' && !hasPoster),
	);
	const playAriaLabel = $derived(
		video?.duration ? m.waitlist_video_play_with_duration({ duration: video.duration }) : m.waitlist_video_play(),
	);

	function startPlayback() {
		if (!video) return;
		if (typeof navigator !== 'undefined' && navigator.onLine === false) {
			errorReason = 'offline';
			stage = 'error';
			return;
		}
		if (!playedOnce) {
			playedOnce = true;
			onPlay?.();
		}
		errorReason = 'failed';
		attempt += 1;
		stage = 'loading';
	}

	function handleReady() {
		if (stage === 'loading') stage = 'playing';
	}

	function handleError() {
		if (stage === 'loading' || stage === 'playing') {
			errorReason = typeof navigator !== 'undefined' && navigator.onLine === false ? 'offline' : 'failed';
			stage = 'error';
		}
	}

	function tryPlay(el: HTMLVideoElement) {
		const playAttempt = el.play?.();
		if (playAttempt && typeof playAttempt.catch === 'function') {
			playAttempt.catch(() => {
				if (stage === 'loading') stage = 'playing';
			});
		}
	}

	$effect(() => {
		if (!video) {
			stage = 'idle';
		}
	});

	$effect(() => {
		const currentAttempt = attempt;
		if (!activeMedia || !videoEl || !video || currentAttempt === 0) return;

		if (video.kind === 'file') {
			if (videoEl.readyState >= 2) handleReady();
			tryPlay(videoEl);
			return;
		}

		if (video.kind !== 'hls') return;

		const el = videoEl;
		const streamSrc = video.src;
		const fallbackSrc = video.fallbackSrc;
		let cancelled = false;
		let destroyHls: (() => void) | null = null;

		import('hls.js')
			.then(({ default: Hls }) => {
				if (cancelled) return;
				if (Hls.isSupported()) {
					const hls = new Hls({
						enableWorker: true,
						lowLatencyMode: false,
						maxBufferLength: 12,
						maxMaxBufferLength: 24,
						backBufferLength: 30,
						startLevel: -1,
					});
					let mediaRecovered = false;
					destroyHls = () => hls.destroy();
					hls.on(Hls.Events.MANIFEST_PARSED, () => {
						if (cancelled) return;
						handleReady();
						tryPlay(el);
					});
					hls.on(Hls.Events.ERROR, (_event, data) => {
						if (cancelled || !data.fatal) return;
						if (data.type === Hls.ErrorTypes.MEDIA_ERROR && !mediaRecovered) {
							mediaRecovered = true;
							hls.recoverMediaError();
							return;
						}
						hls.destroy();
						destroyHls = null;
						handleError();
					});
					hls.loadSource(streamSrc);
					hls.attachMedia(el);
					return;
				}
				if (el.canPlayType('application/vnd.apple.mpegurl') !== '') {
					el.src = streamSrc;
					tryPlay(el);
					return;
				}
				if (fallbackSrc) {
					el.src = fallbackSrc;
					tryPlay(el);
					return;
				}
				handleError();
			})
			.catch(() => {
				if (cancelled) return;
				if (el.canPlayType('application/vnd.apple.mpegurl') !== '') {
					el.src = streamSrc;
					tryPlay(el);
					return;
				}
				handleError();
			});

		return () => {
			cancelled = true;
			destroyHls?.();
			destroyHls = null;
			el.pause();
			el.removeAttribute('src');
			el.load();
		};
	});
</script>

<AuraStage>
	<div class="vs-host">
		<section
			class="vs-frame"
			data-state={effectiveState}
			data-layout={isCardLayout ? 'card' : 'media'}
			aria-label={m.waitlist_video_region()}
			aria-busy={effectiveState === 'loading' ? 'true' : undefined}
		>
		{#if effectiveState === 'empty'}
			<div class="vs-card">
				<div class="vs-card-aura" data-nv-aura-backdrop aria-hidden="true"></div>
				<Mascot agent="nomi" size={32} />
				<p class="vs-badge">
					<span class="vs-dot" aria-hidden="true"></span>
					<span>{m.waitlist_video_empty_badge()}</span>
				</p>
				<h2 class="vs-title">{m.waitlist_video_title()}</h2>
				<p class="vs-detail">{m.waitlist_video_empty_detail()}</p>
			</div>
		{:else if effectiveState === 'idle' && video}
			<button type="button" class="vs-trigger" aria-label={playAriaLabel} onclick={startPlayback}>
				{#if video.poster}
					<img class="vs-poster" src={video.poster} alt={m.waitlist_video_region()} decoding="async" />
					<span class="vs-center">
						<span class="vs-play-pill">
							<span class="vs-play-icon" aria-hidden="true">
								<Play size={18} fill="currentColor" strokeWidth={1.75} />
							</span>
							<span class="vs-play-label">{m.waitlist_video_play()}</span>
							{#if video.duration}
								<span class="vs-duration">{video.duration}</span>
							{/if}
						</span>
					</span>
				{:else}
					<span class="vs-card vs-card-interactive">
						<span class="vs-card-aura" data-nv-aura-backdrop aria-hidden="true"></span>
						<Mascot agent="nomi" size={32} />
						<span class="vs-kicker">{m.waitlist_video_kicker()}</span>
						<span class="vs-title">{m.waitlist_video_title()}</span>
						<span class="vs-detail">{m.waitlist_video_subtitle()}</span>
						<span class="vs-play-pill">
							<span class="vs-play-icon" aria-hidden="true">
								<Play size={18} fill="currentColor" strokeWidth={1.75} />
							</span>
							<span class="vs-play-label">{m.waitlist_video_play()}</span>
							{#if video.duration}
								<span class="vs-duration">{video.duration}</span>
							{/if}
						</span>
					</span>
				{/if}
			</button>
		{:else if effectiveState === 'error' && video}
			<div class="vs-card" role="alert">
				<span class="vs-error-icon" data-tone={errorReason} aria-hidden="true">
					<Icon icon={errorReason === 'offline' ? WifiOff : TriangleAlert} size={20} />
				</span>
				<h2 class="vs-title">
					{errorReason === 'offline' ? m.waitlist_video_offline_title() : m.waitlist_video_error_title()}
				</h2>
				<p class="vs-detail">
					{errorReason === 'offline' ? m.waitlist_video_offline_detail() : m.waitlist_video_error_detail()}
				</p>
				<div class="vs-actions">
					<Button variant="primary" size="lg" onclick={startPlayback}>
						<Icon icon={RotateCw} size={15} />
						<span>{m.waitlist_video_retry()}</span>
					</Button>
					{#if video.watchUrl}
						<Button variant="secondary" size="lg" href={video.watchUrl} target="_blank">
							<span>{m.waitlist_video_open_external()}</span>
							<Icon icon={ExternalLink} size={14} />
						</Button>
					{/if}
				</div>
			</div>
		{:else if video}
			{#key attempt}
				{#if video.kind === 'hls'}
					<video
						bind:this={videoEl}
						class="vs-media"
						controls
						controlslist="nodownload"
						playsinline
						preload="none"
						poster={video.poster}
						aria-label={m.waitlist_video_region()}
						onloadedmetadata={handleReady}
						onloadeddata={handleReady}
						oncanplay={handleReady}
						onplaying={handleReady}
						onerror={handleError}
					>
						{#each video.captions as track (track.lang)}
							<track
								kind="captions"
								src={track.src}
								srclang={track.lang}
								label={track.label}
								default={track.lang === locale}
							/>
						{/each}
					</video>
				{:else if video.kind === 'file'}
					<video
						bind:this={videoEl}
						class="vs-media"
						controls
						controlslist="nodownload"
						autoplay
						playsinline
						preload="none"
						poster={video.poster}
						aria-label={m.waitlist_video_region()}
						onloadedmetadata={handleReady}
						onloadeddata={handleReady}
						oncanplay={handleReady}
						onplaying={handleReady}
						onerror={handleError}
					>
						{#if video.webmSrc}
							<source src={video.webmSrc} type="video/webm" />
						{/if}
						<source src={video.src} type={video.mime} onerror={handleError} />
						{#each video.captions as track (track.lang)}
							<track
								kind="captions"
								src={track.src}
								srclang={track.lang}
								label={track.label}
								default={track.lang === locale}
							/>
						{/each}
					</video>
				{:else}
					<iframe
						class="vs-media"
						src={video.embedUrl}
						title={m.waitlist_video_region()}
						allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
						allowfullscreen
						referrerpolicy="strict-origin-when-cross-origin"
						onload={handleReady}
						onerror={handleError}
					></iframe>
				{/if}
			{/key}
			{#if effectiveState === 'loading'}
				<div class="vs-loading" role="status">
					<span class="vs-spinner" aria-hidden="true"></span>
					<span>{m.waitlist_video_loading()}</span>
				</div>
			{/if}
		{/if}
		</section>
	</div>
</AuraStage>

<style>
	.vs-host {
		width: 100%;
		container-type: inline-size;
	}

	.vs-frame {
		position: relative;
		width: 100%;
		aspect-ratio: 16 / 9;
		overflow: hidden;
		isolation: isolate;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.vs-frame[data-layout='card'] {
		display: flex;
		min-height: 280px;
	}

	.vs-trigger {
		position: relative;
		display: flex;
		width: 100%;
		height: 100%;
		min-height: inherit;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: center;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		user-select: none;
		-webkit-user-select: none;
	}

	.vs-poster,
	.vs-media {
		display: block;
		width: 100%;
		height: 100%;
		border: 0;
		background: var(--nv-surface);
	}

	.vs-poster {
		object-fit: cover;
	}

	.vs-center {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 16px;
	}

	.vs-card {
		position: relative;
		display: flex;
		width: 100%;
		min-height: 100%;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 12px;
		padding: clamp(24px, 5vw, 48px) clamp(20px, 4vw, 40px);
		text-align: center;
		isolation: isolate;
	}

	.vs-card-interactive {
		width: 100%;
	}

	.vs-card-aura {
		position: absolute;
		inset: 0;
		z-index: -1;
		opacity: 0.24;
		pointer-events: none;
	}

	.vs-badge {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		padding: 5px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		line-height: 1.35;
	}

	.vs-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.vs-kicker {
		color: var(--nv-accent-text);
		font-size: var(--nv-text-meta);
		font-weight: 600;
		letter-spacing: 0.01em;
	}

	.vs-title {
		max-width: 28ch;
		margin: 0;
		color: var(--nv-text);
		font-size: clamp(20px, 2.5vw, 28px);
		font-weight: 600;
		line-height: 1.18;
		letter-spacing: -0.025em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.vs-detail {
		max-width: 46ch;
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
		line-height: 1.55;
		text-wrap: pretty;
		overflow-wrap: anywhere;
	}

	.vs-play-pill {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		min-height: 48px;
		max-width: 100%;
		margin-top: 4px;
		padding: 0 20px 0 16px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		box-shadow: var(--nv-shadow-float);
		font-size: 14.5px;
		font-weight: 600;
		line-height: 1.2;
		transition:
			transform var(--nv-dur-fast) var(--nv-ease-out),
			background-color var(--nv-dur-fast) ease,
			box-shadow var(--nv-dur-fast) var(--nv-ease-out);
	}

	.vs-play-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		transform: translateX(1px);
	}

	.vs-play-label {
		white-space: nowrap;
	}

	.vs-duration {
		padding: 3px 8px;
		border-radius: var(--nv-r-pill);
		background: color-mix(in oklab, var(--nv-accent-ink) 16%, transparent);
		font-size: var(--nv-text-meta);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.vs-trigger:active .vs-play-pill {
		transform: scale(0.97);
	}

	.vs-error-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 42px;
		height: 42px;
		border-radius: var(--nv-r-pill);
		color: var(--nv-text);
	}

	.vs-error-icon[data-tone='failed'] {
		background: var(--nv-danger-soft);
	}

	.vs-error-icon[data-tone='offline'] {
		background: var(--nv-warn-soft);
	}

	.vs-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 10px;
		width: 100%;
		margin-top: 6px;
	}

	.vs-loading {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		color: var(--nv-text);
		font-size: var(--nv-text-body);
		font-weight: 500;
		backdrop-filter: blur(4px);
	}

	.vs-spinner {
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		border: 2px solid var(--nv-border-strong);
		border-top-color: var(--nv-accent);
	}

	@media (hover: hover) and (pointer: fine) {
		.vs-trigger:hover .vs-play-pill {
			background: color-mix(in oklab, var(--nv-accent) 90%, var(--nv-text));
			transform: translateY(-1px);
		}
	}

	@media (prefers-reduced-motion: no-preference) {
		.vs-spinner {
			animation: vs-spin 0.9s linear infinite;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.vs-play-pill {
			transition: background-color var(--nv-dur-fast) ease;
		}

		.vs-trigger:active .vs-play-pill {
			transform: none;
		}
	}

	@keyframes vs-spin {
		to {
			transform: rotate(360deg);
		}
	}

	@container (max-width: 520px) {
		.vs-frame[data-layout='card'] {
			aspect-ratio: auto;
			min-height: 240px;
		}

		.vs-card {
			padding: 24px 16px;
			gap: 10px;
		}

		.vs-title {
			font-size: 19px;
		}
	}

	@container (max-width: 440px) {
		.vs-play-pill {
			min-height: 44px;
			padding: 8px 16px 8px 14px;
			gap: 8px;
			font-size: var(--nv-text-control);
			flex-wrap: wrap;
		}

		.vs-play-label {
			white-space: normal;
		}

		.vs-actions {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.vs-actions :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
		}
	}
</style>
