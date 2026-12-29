<script lang="ts">
	import '$lib/ui/tokens.css';
	import { onMount } from 'svelte';
	import { Moon, Sun } from '@lucide/svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { m } from '$lib/paraglide/messages';
	import { getLocale, setLocale } from '$lib/paraglide/runtime';
	import { applyTheme } from '$lib/theme';
	import Button from '$lib/ui/primitives/Button.svelte';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';

	let { data } = $props();

	let zone = $state('UTC');
	let theme = $state<'light' | 'dark'>('light');

	const locale = getLocale();
	const lang = legalLang(locale);
	const otherLocale = locale === 'en' ? 'id' : 'en';
	const switchLangLabel = otherLocale === 'id' ? 'Ganti bahasa ke Bahasa Indonesia' : 'Switch language to English';

	onMount(() => {
		zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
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

	const until = $derived.by(() => {
		if (!data.until) return null;
		const at = new Date(data.until);
		if (Number.isNaN(at.getTime())) return null;
		const time = new Intl.DateTimeFormat(locale === 'id' ? 'id-ID' : 'en-GB', {
			weekday: 'short',
			day: 'numeric',
			month: 'short',
			hour: '2-digit',
			minute: '2-digit',
			hourCycle: 'h23',
			timeZone: zone,
			timeZoneName: 'short',
		}).format(at);
		return m.maintenance_until({ time });
	});
</script>

<svelte:head>
	<title>{m.maintenance_title()} · {m.app_name()}</title>
	<meta name="robots" content="noindex, nofollow" />
</svelte:head>

<div class="mt-root" data-nv-root data-theme={theme}>
	<PublicShell homeHref="/" homeLabel={m.app_name()} navLabel={m.public_nav_label()} nav={[]}>
		{#snippet trailing()}
			<button
				type="button"
				class="mt-link mt-theme"
				aria-label={theme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
				aria-pressed={theme === 'dark'}
				onclick={toggleTheme}
			>
				<Icon icon={theme === 'dark' ? Sun : Moon} size={16} />
			</button>
			<button type="button" class="mt-link" aria-label={m.public_language()} title={switchLangLabel} onclick={() => setLocale(otherLocale)}>
				{otherLocale.toUpperCase()}
			</button>
		{/snippet}
		{#snippet footer()}
			<div class="mt-footer">
				<span>{m.public_footer_line()}</span>
				<nav class="mt-footer-links" aria-label={m.public_nav_label()}>
					<a href={legalHref('ketentuan', lang)}>{m.public_footer_terms()}</a>
					<a href={legalHref('privasi', lang)}>{m.public_footer_privacy()}</a>
				</nav>
			</div>
		{/snippet}
		<section class="mt-stage" aria-labelledby="mt-title">
			<div class="mt-crew" aria-hidden="true">
				<Mascot agent="koda" size={32} live mood="thinking" />
				<Mascot agent="nomi" size={32} live mood="thinking" />
			</div>
			<h1 id="mt-title" class="mt-title">{m.maintenance_title()}</h1>
			<p class="mt-body">{m.maintenance_body()}</p>
			{#if data.message}<p class="mt-note">{data.message}</p>{/if}
			{#if until}<p class="mt-until">{until}</p>{/if}
			<div class="mt-actions">
				<Button variant="primary" href="/">{m.maintenance_retry()}</Button>
			</div>
		</section>
	</PublicShell>
</div>

<style>
	.mt-root {
		min-height: 100svh;
		font-family: var(--nm-sans);
		-webkit-font-smoothing: antialiased;
	}

	.mt-link {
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

	.mt-theme {
		min-width: 36px;
		padding-inline: 8px;
	}

	.mt-link:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.mt-stage {
		width: var(--ps-column);
		max-width: 520px;
		margin-inline: auto;
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: flex-start;
		justify-content: center;
		gap: 14px;
		padding-block: clamp(48px, 12vh, 112px);
	}

	.mt-crew {
		display: inline-flex;
		align-items: flex-end;
		gap: 10px;
		margin-bottom: 4px;
	}

	.mt-title {
		margin: 0;
		font-size: clamp(26px, 3.2vw, 32px);
		line-height: 1.15;
		letter-spacing: -0.03em;
		font-weight: 500;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.mt-body {
		margin: 0;
		font-size: 15.5px;
		line-height: 1.6;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.mt-note {
		margin: 2px 0 0;
		padding: 12px 14px;
		width: 100%;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		font-size: 14px;
		line-height: 1.55;
		color: var(--nv-text);
		white-space: pre-line;
	}

	.mt-until {
		margin: 0;
		font-family: var(--nm-mono);
		font-size: 12.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mt-actions {
		padding-top: 6px;
	}

	.mt-footer {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 24px;
	}

	.mt-footer-links {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 18px;
	}

	.mt-footer-links a {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.mt-footer-links a:hover {
		color: var(--nv-text);
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	@media (pointer: coarse) {
		.mt-link {
			min-width: 44px;
			min-height: 44px;
		}

		.mt-footer-links a {
			min-height: 44px;
		}
	}
</style>
