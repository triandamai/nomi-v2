<script lang="ts">
	import '$lib/ui/tokens.css';
	import { onMount } from 'svelte';
	import { Moon, Sun } from '@lucide/svelte';
	import { page } from '$app/state';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import StatusPage from '$lib/errors/StatusPage.svelte';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { m } from '$lib/paraglide/messages';
	import { getLocale, setLocale } from '$lib/paraglide/runtime';
	import { applyTheme } from '$lib/theme';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';

	const notFound = $derived(page.status === 404);
	const locale = getLocale();
	const lang = legalLang(locale);
	const otherLocale = locale === 'en' ? 'id' : 'en';
	const switchLangLabel = otherLocale === 'id' ? 'Ganti bahasa ke Bahasa Indonesia' : 'Switch language to English';

	let theme = $state<'light' | 'dark'>('light');

	onMount(() => {
		const docTheme = document.documentElement.dataset.theme;
		if (docTheme === 'dark' || docTheme === 'light') {
			theme = docTheme;
		} else if (window.matchMedia('(prefers-color-scheme: dark)').matches) {
			theme = 'dark';
		}
	});

	function toggleTheme() {
		const next: 'light' | 'dark' = theme === 'dark' ? 'light' : 'dark';
		theme = next;
		applyTheme(next);
		void fetch('/waitlist/theme', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ theme: next }),
		}).catch(() => undefined);
	}
</script>

<svelte:head>
	<title>{notFound ? m.error_404_title() : m.error_500_title()} · {m.app_name()}</title>
	<meta name="robots" content="noindex, nofollow" />
</svelte:head>

<div class="er-root" data-nv-root data-theme={theme}>
	<PublicShell
		homeHref="/"
		homeLabel={m.app_name()}
		navLabel={m.public_nav_label()}
		nav={[{ label: m.public_nav_manifesto(), href: '/manifesto' }]}
	>
		{#snippet trailing()}
			<button
				type="button"
				class="er-link er-theme"
				aria-label={theme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
				aria-pressed={theme === 'dark'}
				onclick={toggleTheme}
			>
				<Icon icon={theme === 'dark' ? Sun : Moon} size={16} />
			</button>
			<button type="button" class="er-link" aria-label={m.public_language()} title={switchLangLabel} onclick={() => setLocale(otherLocale)}>
				{otherLocale.toUpperCase()}
			</button>
		{/snippet}
		{#snippet footer()}
			<div class="er-footer">
				<span>{m.public_footer_line()}</span>
				<nav class="er-footer-links" aria-label={m.public_nav_label()}>
					<a href="/manifesto">{m.public_nav_manifesto()}</a>
					<a href={legalHref('ketentuan', lang)}>{m.public_footer_terms()}</a>
					<a href={legalHref('privasi', lang)}>{m.public_footer_privacy()}</a>
				</nav>
			</div>
		{/snippet}
		<StatusPage status={page.status} message={page.error?.message} inShell />
	</PublicShell>
</div>

<style>
	.er-root {
		min-height: 100svh;
		font-family: var(--nm-sans);
		-webkit-font-smoothing: antialiased;
	}

	.er-link {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 40px;
		min-height: 36px;
		padding-inline: 10px;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		transition:
			background-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.er-theme {
		min-width: 36px;
		padding-inline: 8px;
	}

	.er-link:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.er-footer {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 24px;
	}

	.er-footer-links {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 18px;
	}

	.er-footer-links a {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.er-footer-links a:hover {
		color: var(--nv-text);
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	@media (pointer: coarse) {
		.er-link {
			min-width: 44px;
			min-height: 44px;
		}

		.er-footer-links a {
			min-height: 44px;
		}
	}
</style>
