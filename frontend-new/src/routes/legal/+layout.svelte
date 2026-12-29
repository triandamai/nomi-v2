<script lang="ts">
	import '$lib/ui/tokens.css';
	import { goto, invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { Moon, Sun } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { applyTheme } from '$lib/theme';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';

	let { data, children } = $props();

	let themeOverride = $state<'light' | 'dark' | null>(null);
	const theme = $derived(themeOverride ?? data.theme);

	$effect(() => {
		if (themeOverride && data.theme === themeOverride) themeOverride = null;
	});

	async function toggleTheme() {
		const prev = theme;
		const next: 'light' | 'dark' = prev === 'dark' ? 'light' : 'dark';
		themeOverride = next;
		applyTheme(next);
		try {
			const res = await fetch('/waitlist/theme', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ theme: next }),
			});
			if (res.ok) {
				await invalidateAll();
				return;
			}
		} catch {
			themeOverride = prev === data.theme ? null : prev;
			applyTheme(prev);
			return;
		}
		themeOverride = prev === data.theme ? null : prev;
		applyTheme(prev);
	}

	const lang = $derived(legalLang(page.url.searchParams.get('lang')));
	const locale = $derived({ locale: lang });
	const otherLang = $derived(lang === 'en' ? 'id' : 'en');
	const switchLangLabel = $derived(otherLang === 'id' ? 'Ganti bahasa ke Bahasa Indonesia' : 'Switch language to English');
	const homeHref = $derived(data.waitlistActive ? data.waitlist : data.home);
	const homeLabel = $derived(data.waitlistActive ? m.public_home({}, locale) : m.app_name({}, locale));
	const legalHubHref = $derived(lang === 'en' ? '/legal?lang=en' : '/legal');
	const nav = $derived([
		{ label: m.public_nav_manifesto({}, locale), href: '/manifesto', current: false },
	]);

	function switchLanguage(next: string) {
		const url = new URL(page.url);
		if (next === 'en') url.searchParams.set('lang', 'en');
		else url.searchParams.delete('lang');
		void goto(url.pathname + url.search, { noScroll: true });
	}
</script>

<div class="lg-root" data-nv-root data-theme={theme}>
	<PublicShell
		{homeHref}
		{homeLabel}
		navLabel={m.public_nav_label({}, locale)}
		{nav}
	>
		{#snippet trailing()}
			<button
				type="button"
				class="lg-link lg-theme"
				aria-label={theme === 'dark' ? m.home_nav_theme_light({}, locale) : m.home_nav_theme_dark({}, locale)}
				aria-pressed={theme === 'dark'}
				onclick={toggleTheme}
			>
				<Icon icon={theme === 'dark' ? Sun : Moon} size={16} />
			</button>
			<button
				type="button"
				class="lg-link"
				aria-label={m.public_language({}, locale)}
				title={switchLangLabel}
				onclick={() => switchLanguage(otherLang)}
			>
				{otherLang.toUpperCase()}
			</button>
		{/snippet}
		{#snippet footer()}
			<div class="lg-footer">
				<span>{m.public_footer_line({}, locale)}</span>
				<nav class="lg-footer-links" aria-label={m.public_nav_label({}, locale)}>
					<a href="/manifesto">{m.public_nav_manifesto({}, locale)}</a>
					<a href={legalHref('ketentuan', lang)}>{m.public_footer_terms({}, locale)}</a>
					<a href={legalHref('privasi', lang)}>{m.public_footer_privacy({}, locale)}</a>
					{#if !data.waitlistActive}
						<a href={legalHubHref}>{m.legal_nav_all({}, locale)}</a>
					{/if}
					{#if !data.signedIn && !data.waitlistActive}
						<a href={data.signIn}>{m.public_sign_in({}, locale)}</a>
					{/if}
				</nav>
			</div>
		{/snippet}
		{@render children()}
	</PublicShell>
</div>

<style>
	.lg-root {
		min-height: 100svh;
		font-family: var(--nm-sans);
		-webkit-font-smoothing: antialiased;
	}

	.lg-root :global(.ps-root) {
		--ps-column: min(980px, 100% - 2 * var(--ps-gutter));
	}

	.lg-link {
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
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.lg-theme {
		min-width: 36px;
		padding-inline: 8px;
	}

	.lg-link:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.lg-link:active {
		transform: scale(0.97);
	}

	.lg-footer {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 24px;
	}

	.lg-footer-links {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 18px;
	}

	.lg-footer-links a {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.lg-footer-links a:hover {
		color: var(--nv-text);
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	@media (pointer: coarse) {
		.lg-link {
			min-width: 44px;
			min-height: 44px;
		}

		.lg-footer-links a {
			min-height: 44px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.lg-link:active {
			transform: none;
		}
	}

	@media print {
		.lg-root :global(.ps-bar),
		.lg-root :global(.ps-footer),
		.lg-root :global(.ps-aura) {
			display: none;
		}
	}
</style>
