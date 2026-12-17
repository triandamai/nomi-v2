<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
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
	const isVideo = $derived(/\.(mp4|webm|mov|m4v|ogg)(\?|#|$)/i.test(customUrl));
</script>

<AuraStage flush>
	{#if customUrl}
		<div class="st-window">
			{#if isVideo}
				<video
					src={customUrl}
					autoplay
					muted
					loop
					playsinline
					controls
					preload="metadata"
					aria-label={alt}
				>
					<track kind="captions" />
				</video>
			{:else}
				<img
					src={customUrl}
					{alt}
					loading={priority ? 'eager' : 'lazy'}
					fetchpriority={priority ? 'high' : 'auto'}
					decoding="async"
				/>
			{/if}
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
