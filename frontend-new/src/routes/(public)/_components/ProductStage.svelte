<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
	import AuraStage from './AuraStage.svelte';

	type Props = {
		view: 'home' | 'build';
		theme: 'light' | 'dark';
		alt: string;
		priority?: boolean;
	};

	let { view, theme, alt, priority = false }: Props = $props();

	const HEIGHTS = { home: 900, build: 800 } as const;

	const locale = getLocale() === 'en' ? 'en' : 'id';
	const desktop = $derived(`/waitlist/${view}-desktop-${theme}-${locale}.webp`);
	const mobile = $derived(`/waitlist/${view}-mobile-${theme}-${locale}.webp`);
</script>

<AuraStage flush>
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
</AuraStage>

<style>
	.st-window {
		display: block;
	}

	.st-window img {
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
	}
</style>
