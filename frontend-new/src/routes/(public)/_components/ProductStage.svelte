<script lang="ts">
	import { Play } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { attachStreamVideo, isVideoSource } from '$lib/media/hls';
	import AuraStage from './AuraStage.svelte';

	type Props = {
		view: 'home' | 'build';
		theme: 'light' | 'dark';
		alt: string;
		assetUrl?: string;
		priority?: boolean;
	};

	let { view, theme, alt, assetUrl = '', priority = false }: Props = $props();

	const HEIGHTS = { home: 900, build: 800 } as const;

	const locale = getLocale() === 'en' ? 'en' : 'id';
	const desktop = $derived(`/waitlist/${view}-desktop-${theme}-${locale}.webp`);
	const mobile = $derived(`/waitlist/${view}-mobile-${theme}-${locale}.webp`);
	const customUrl = $derived(assetUrl.trim());
	const isVideo = $derived(isVideoSource(customUrl));

	let playing = $state(false);
	let videoEl = $state<HTMLVideoElement | undefined>(undefined);

	$effect(() => {
		if (!playing || !videoEl || !isVideo || !customUrl) return;
		return attachStreamVideo(videoEl, { src: customUrl, autoplay: true });
	});
</script>

<AuraStage flush>
	{#if customUrl && isVideo}
		<div class="st-window">
			{#if playing}
				<video
					bind:this={videoEl}
					controls
					controlslist="nodownload"
					playsinline
					preload="none"
					poster={desktop}
					aria-label={alt}
					onerror={() => (playing = false)}
				>
					<track kind="captions" />
				</video>
			{:else}
				<button type="button" class="st-play-facade" aria-label={m.waitlist_video_play()} onclick={() => (playing = true)}>
					<picture class="st-poster">
						<source media="(max-width: 640px)" srcset={mobile} width="390" height="844" />
						<img
							src={desktop}
							width="1440"
							height={HEIGHTS[view]}
							{alt}
							loading={priority ? 'eager' : 'lazy'}
							fetchpriority={priority ? 'high' : 'auto'}
							decoding="async"
						/>
					</picture>
					<span class="st-play-pill" aria-hidden="true">
						<Play size={18} fill="currentColor" strokeWidth={1.75} />
						<span>{m.waitlist_video_play()}</span>
					</span>
				</button>
			{/if}
		</div>
	{:else if customUrl}
		<div class="st-window">
			<img
				src={customUrl}
				{alt}
				loading={priority ? 'eager' : 'lazy'}
				fetchpriority={priority ? 'high' : 'auto'}
				decoding="async"
			/>
		</div>
	{:else}
		<picture class="st-window">
			<source media="(max-width: 640px)" srcset={mobile} width="390" height="844" />
			<img
				src={desktop}
				width="1440"
				height={HEIGHTS[view]}
				{alt}
				loading={priority ? 'eager' : 'lazy'}
				fetchpriority={priority ? 'high' : 'auto'}
				decoding="async"
			/>
		</picture>
	{/if}
</AuraStage>

<style>
	.st-window {
		display: block;
	}

	.st-window img,
	.st-window video {
		display: block;
		width: 100%;
		height: auto;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
	}

	.st-play-facade {
		position: relative;
		display: block;
		width: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		cursor: pointer;
	}

	.st-poster {
		display: block;
	}

	.st-play-pill {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 46px;
		padding: 0 18px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 14px;
		font-weight: 600;
		box-shadow: var(--nv-shadow-float);
	}

	@media (max-width: 640px) {
		.st-window img {
			width: min(300px, 100%);
			margin-inline: auto;
			aspect-ratio: 390 / 600;
			object-fit: cover;
			object-position: top;
			border-radius: 26px 26px 0 0;
		}

		.st-window video {
			width: 100%;
			border-radius: var(--nv-r-md);
		}
	}
</style>
