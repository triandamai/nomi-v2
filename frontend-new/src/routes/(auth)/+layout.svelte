<script lang="ts">
	import { playIcons } from '$lib/ui/iconMotion';
	import '$lib/ui/tokens.css';
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { Moon, Sun } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { m } from '$lib/paraglide/messages';
	import { getLocale, setLocale } from '$lib/paraglide/runtime';
	import { applyTheme } from '$lib/theme';
	import AuthShell, { type AuthShellMember } from '$lib/ui/shells/AuthShell.svelte';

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

	const locale = getLocale();
	const otherLocale = locale === 'en' ? 'id' : 'en';
	const switchLangLabel = otherLocale === 'id' ? 'Ganti bahasa ke Bahasa Indonesia' : 'Switch language to English';
	const lang = legalLang(locale);
	const layout = $derived(page.data.layout === 'split' ? 'editorial' : 'centered');
	const crew: AuthShellMember[] = [
		{ agent: 'koda', name: 'Koda', role: m.waitlist_crew_koda_role() },
		{ agent: 'sora', name: 'Sora', role: m.waitlist_crew_sora_role() },
		{ agent: 'iris', name: 'Iris', role: m.waitlist_crew_iris_role() },
		{ agent: 'rena', name: 'Rena', role: m.waitlist_crew_rena_role() },
	];

	$effect(() => playIcons(document));
</script>

{#if page.data.layout === 'onboarding'}
	{@render children()}
{:else}
<div class="al-root" data-nv-root data-theme={theme}>
	<AuthShell {layout} homeHref={data.home} homeLabel={m.app_name()} {crew}>
		{#snippet top()}
			<button
				type="button"
				class="al-lang al-theme"
				aria-label={theme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
				aria-pressed={theme === 'dark'}
				onclick={toggleTheme}
			>
				<Icon icon={theme === 'dark' ? Sun : Moon} size={16} />
			</button>
			<button type="button" class="al-lang" aria-label={m.public_language()} title={switchLangLabel} onclick={() => setLocale(otherLocale)}>
				{otherLocale.toUpperCase()}
			</button>
		{/snippet}

		{#snippet footer()}
			<nav class="al-legal" aria-label={m.public_nav_label()}>
				<a href="/manifesto">{m.public_nav_manifesto()}</a>
				<a href={legalHref('ketentuan', lang)}>{m.public_footer_terms()}</a>
				<a href={legalHref('privasi', lang)}>{m.public_footer_privacy()}</a>
			</nav>
		{/snippet}

		{@render children()}
	</AuthShell>
</div>
{/if}

<style>
	.al-root {
		min-height: 100svh;
		font-family: var(--nm-sans);
		-webkit-font-smoothing: antialiased;
	}

	.al-lang {
		display: inline-flex;
		min-width: 40px;
		min-height: 36px;
		align-items: center;
		justify-content: center;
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

	.al-theme {
		min-width: 36px;
		padding-inline: 8px;
	}

	@media (hover: hover) {
		.al-lang:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	@media (pointer: coarse) {
		.al-lang {
			min-width: 44px;
			min-height: 44px;
		}
	}

	.al-legal {
		display: flex;
		flex-wrap: wrap;
		gap: 0 18px;
	}

	.al-legal a {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	@media (hover: hover) {
		.al-legal a:hover {
			color: var(--nv-text);
			text-decoration: underline;
			text-underline-offset: 3px;
		}
	}

	@media (pointer: coarse) {
		.al-legal a {
			min-height: 44px;
		}
	}
</style>
