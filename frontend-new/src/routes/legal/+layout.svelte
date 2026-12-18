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
	const legalHubHref = $derived(lang === 'en' ? '/legal?lang=en' : '/legal');
	const nav = $derived([
		{ label: m.public_nav_manifesto({}, locale), href: '/manifesto', current: false },
	]);
	const ctaHref = $derived(data.waitlistActive ? `${data.waitlist}#join` : data.register);
	const ctaLabel = $derived(data.waitlistActive ? m.waitlist_form_submit({}, locale) : m.landing_try_free({}, locale));

	function switchLanguage(next: string) {
		const url = new URL(page.url);
		if (next === 'en') url.searchParams.set('lang', 'en');
		else url.searchParams.delete('lang');
		void goto(url.pathname + url.search, { noScroll: true });
	}
</script>

<div class="lg-root" data-nv-root data-theme={theme}>
	<PublicShell
		homeHref={data.home}
		homeLabel={m.public_home({}, locale)}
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
				onclick={() => switchLanguage(otherLang)}
			>
				{otherLang.toUpperCase()}
			</button>
			{#if !data.signedIn}
				<a class="lg-cta" href={ctaHref}>{ctaLabel}</a>
			{/if}
		{/snippet}
		{#snippet footer()}
			<div class="lg-footer">
				<span>{m.public_footer_line({}, locale)}</span>
				<nav class="lg-footer-links" aria-label={m.public_nav_label({}, locale)}>
					<a href="/manifesto">{m.public_nav_manifesto({}, locale)}</a>
					<a href={legalHref('ketentuan', lang)}>{m.public_footer_terms({}, locale)}</a>
					<a href={legalHref('privasi', lang)}>{m.public_footer_privacy({}, locale)}</a>
					<a href={legalHubHref}>{m.legal_nav_all({}, locale)}</a>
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

	.lg-link,
	.lg-cta {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-height: 36px;
		padding-inline: 10px;
		border: 0;
		border-radius: var(--nv-r-md);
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

	.lg-link {
		min-width: 40px;
		background: transparent;
		color: var(--nv-text-2);
	}

	.lg-theme {
		min-width: 36px;
		padding-inline: 8px;
	}

	.lg-link:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.lg-cta {
		margin-inline-start: 8px;
		padding-inline: 14px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-weight: 600;
	}

	.lg-cta:hover {
		background: color-mix(in oklab, var(--nv-accent) 90%, black);
	}

	.lg-link:active,
	.lg-cta:active {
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

	@media (max-width: 760px) {
		.lg-cta {
			display: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.lg-link:active,
		.lg-cta:active {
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
