<script lang="ts">
	import '$lib/ui/tokens.css';
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { Moon, Sun } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale, setLocale } from '$lib/paraglide/runtime';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { applyTheme } from '$lib/theme';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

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

	const locale = getLocale();
	const lang = legalLang(locale);
	const otherLocale = locale === 'en' ? 'id' : 'en';
	const nav = $derived([
		{ label: m.public_nav_manifesto(), href: '/manifesto', current: page.url.pathname === '/manifesto' },
		...(data.play ? [{ label: m.public_nav_play(), href: data.play }] : []),
	]);
</script>

<svelte:head>
	{#if data.turnstileSiteKey && (page.url.pathname === '/' || page.url.pathname === '/waitlist' || page.url.pathname === '/manifesto')}
		<script src="https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit" async defer></script>
	{/if}
</svelte:head>

<div class="pl-root" data-nv-root data-theme={theme}>
	<PublicShell homeHref={data.waitlistHome} homeLabel={m.public_home()} navLabel={m.public_nav_label()} {nav}>
		{#snippet trailing()}
			<button
				type="button"
				class="pl-link pl-theme"
				aria-label={theme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
				aria-pressed={theme === 'dark'}
				onclick={toggleTheme}
			>
				<Icon icon={theme === 'dark' ? Sun : Moon} size={16} />
			</button>
			<button type="button" class="pl-link" aria-label={m.public_language()} onclick={() => setLocale(otherLocale)}>
				{otherLocale.toUpperCase()}
			</button>
			{#if !data.signedIn && page.url.pathname !== data.waitlistHome && !page.url.pathname.startsWith('/waitlist')}
				<a class="pl-cta" href={`${data.waitlistHome}#join`}>{m.waitlist_form_submit()}</a>
			{/if}
		{/snippet}
		{#snippet footer()}
			<div class="pl-footer">
				<span>{m.public_footer_line()}</span>
				<nav class="pl-footer-links" aria-label={m.public_nav_label()}>
					<a href="/manifesto">{m.public_nav_manifesto()}</a>
					<a href={legalHref('ketentuan', lang)}>{m.public_footer_terms()}</a>
					<a href={legalHref('privasi', lang)}>{m.public_footer_privacy()}</a>
					{#if !data.signedIn}
						<a href={data.signIn}>{m.public_sign_in()}</a>
					{/if}
				</nav>
			</div>
		{/snippet}
		{@render children()}
	</PublicShell>
</div>

<style>
	.pl-root {
		min-height: 100svh;
		font-family: var(--nm-sans);
		-webkit-font-smoothing: antialiased;
	}

	.pl-link,
	.pl-cta {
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

	.pl-link {
		min-width: 40px;
		background: transparent;
		color: var(--nv-text-2);
	}

	.pl-theme {
		min-width: 36px;
		padding-inline: 8px;
	}

	.pl-link:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.pl-cta {
		margin-inline-start: 8px;
		padding-inline: 14px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-weight: 600;
	}

	.pl-cta:hover {
		background: color-mix(in oklab, var(--nv-accent) 90%, black);
	}

	.pl-link:active,
	.pl-cta:active {
		transform: scale(0.97);
	}

	.pl-footer {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 24px;
	}

	.pl-footer-links {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 18px;
	}

	.pl-footer-links a {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.pl-footer-links a:hover {
		color: var(--nv-text);
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	@media (max-width: 760px) {
		.pl-cta {
			display: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pl-link:active,
		.pl-cta:active {
			transform: none;
		}
	}
</style>
