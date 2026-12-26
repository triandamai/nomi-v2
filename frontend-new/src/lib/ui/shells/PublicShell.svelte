<script lang="ts">
	import { onMount, type Snippet } from 'svelte';

	export type PublicNavItem = {
		label: string;
		href: string;
		current?: boolean;
	};

	type Props = {
		homeHref: string;
		homeLabel: string;
		navLabel: string;
		nav: PublicNavItem[];
		trailing?: Snippet;
		footer?: Snippet;
		children: Snippet;
	};

	let { homeHref, homeLabel, navLabel, nav, trailing, footer, children }: Props = $props();

	let scrolled = $state(false);

	onMount(() => {
		const update = () => {
			const next = window.scrollY > 8;
			if (next !== scrolled) scrolled = next;
		};
		update();
		window.addEventListener('scroll', update, { passive: true });
		return () => window.removeEventListener('scroll', update);
	});
</script>

<div class="ps-root">
	<div class="ps-aura" data-nv-aura-backdrop aria-hidden="true"></div>
	<header class="ps-bar" data-scrolled={scrolled ? '' : undefined}>
		<div class="ps-bar-inner">
			<a class="ps-home" href={homeHref} aria-label={homeLabel}>
				<img
					class="ps-logo ps-logo-light"
					src="/brand/nomi-logo-light.webp"
					alt="Nomi"
					width="78"
					height="22"
					decoding="sync"
					fetchpriority="high"
				/>
				<img
					class="ps-logo ps-logo-dark"
					src="/brand/nomi-logo-dark.webp"
					alt="Nomi"
					width="78"
					height="22"
					decoding="sync"
					fetchpriority="high"
				/>
			</a>
			<nav class="ps-nav" aria-label={navLabel}>
				{#each nav as item (item.href)}
					<a class="ps-link" href={item.href} aria-current={item.current ? 'page' : undefined}>{item.label}</a>
				{/each}
			</nav>
			{#if trailing}
				<div class="ps-trailing">
					{@render trailing()}
				</div>
			{/if}
		</div>
	</header>
	<main class="ps-main">
		{@render children()}
	</main>
	{#if footer}
		<footer class="ps-footer">
			<div class="ps-footer-inner">
				{@render footer()}
			</div>
		</footer>
	{/if}
</div>

<style>
	:global(html:has(.ps-root)) {
		scroll-padding-block-start: 80px;
	}

	.ps-root {
		--ps-gutter: clamp(20px, 4vw, 32px);
		--ps-column: min(680px, 100% - 2 * var(--ps-gutter));
		position: relative;
		display: flex;
		min-height: 100svh;
		flex-direction: column;
		isolation: isolate;
		overflow-x: clip;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.ps-aura {
		position: absolute;
		inset: 0 0 auto;
		z-index: -1;
		height: min(980px, 120dvh);
		opacity: var(--nv-aura-wash-opacity);
		mask-image: linear-gradient(to bottom, black 35%, transparent);
		pointer-events: none;
	}

	.ps-bar {
		position: sticky;
		top: 0;
		z-index: 40;
		background-color: transparent;
		border-bottom: 1px solid transparent;
		transition:
			background-color var(--nv-dur-fast) ease,
			border-bottom-color var(--nv-dur-fast) ease;
	}

	.ps-bar[data-scrolled] {
		background-color: var(--nv-bg);
		border-bottom-color: var(--nv-border);
	}

	@media (prefers-reduced-motion: reduce) {
		.ps-bar {
			transition: none;
		}
	}

	.ps-bar-inner {
		display: flex;
		min-height: 64px;
		width: var(--ps-column);
		margin-inline: auto;
		align-items: center;
		gap: 20px;
	}

	.ps-home {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 44px;
		flex-shrink: 0;
		color: var(--nv-text);
		text-decoration: none;
	}

	.ps-logo {
		display: block;
		height: 22px;
		width: auto;
	}

	.ps-logo-dark {
		display: none;
	}

	:global([data-theme='dark']) .ps-logo-light {
		display: none;
	}

	:global([data-theme='dark']) .ps-logo-dark {
		display: block;
	}

	@media (prefers-color-scheme: dark) {
		:global([data-nv-root][data-theme='system']) .ps-logo-light {
			display: none;
		}

		:global([data-nv-root][data-theme='system']) .ps-logo-dark {
			display: block;
		}
	}

	.ps-nav {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 2px;
		margin-inline-start: auto;
		padding-block: 4px;
		overflow-x: auto;
		scrollbar-width: none;
	}

	.ps-link {
		display: inline-flex;
		align-items: center;
		min-height: 36px;
		padding-inline: 10px;
		border-radius: var(--nv-r-md);
		color: var(--nv-text-2);
		font-size: 14px;
		font-weight: 500;
		text-decoration: none;
		white-space: nowrap;
		flex-shrink: 0;
		transition:
			color var(--nv-dur-fast) ease,
			background-color var(--nv-dur-fast) ease;
	}

	.ps-link:hover {
		color: var(--nv-text);
		background: var(--nv-surface-hover);
	}

	.ps-link[aria-current='page'] {
		color: var(--nv-text);
	}

	.ps-trailing {
		display: flex;
		align-items: center;
		gap: 2px;
		flex-shrink: 0;
	}

	.ps-main {
		display: flex;
		flex: 1;
		flex-direction: column;
	}

	.ps-footer {
		border-top: 1px solid var(--nv-border);
	}

	.ps-footer-inner {
		width: var(--ps-column);
		margin-inline: auto;
		padding: 28px 0 calc(28px + env(safe-area-inset-bottom));
		color: var(--nv-text-3);
		font-size: 13px;
	}

	@media (max-width: 640px) {
		.ps-bar-inner {
			gap: 8px;
		}
	}

	@media (max-width: 379px) {
		.ps-logo {
			height: 20px;
		}
	}
</style>
