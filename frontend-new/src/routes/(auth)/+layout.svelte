<script lang="ts">
	import { playIcons } from '$lib/ui/iconMotion';
	import '$lib/ui/tokens.css';
	import { page } from '$app/state';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { m } from '$lib/paraglide/messages';
	import { getLocale, setLocale } from '$lib/paraglide/runtime';
	import AuthShell, { type AuthShellMember } from '$lib/ui/shells/AuthShell.svelte';

	let { data, children } = $props();

	const locale = getLocale();
	const otherLocale = locale === 'en' ? 'id' : 'en';
	const lang = legalLang(locale);
	const layout = $derived(page.data.layout === 'split' ? 'editorial' : 'centered');
	const crew: AuthShellMember[] = [
		{ agent: 'koda', name: 'Koda', role: m.waitlist_crew_koda_role() },
		{ agent: 'dana', name: 'Dana', role: m.waitlist_crew_dana_role() },
		{ agent: 'kala', name: 'Kala', role: m.waitlist_crew_kala_role() },
		{ agent: 'sora', name: 'Sora', role: m.waitlist_crew_sora_role() },
		{ agent: 'rena', name: 'Rena', role: m.waitlist_crew_rena_role() },
	];

	$effect(() => playIcons(document));
</script>

{#if page.data.layout === 'onboarding'}
	{@render children()}
{:else}
<div class="al-root" data-nv-root data-theme={data.theme}>
	<AuthShell {layout} homeHref={data.home} homeLabel={m.app_name()} {crew}>
		{#snippet top()}
			<button type="button" class="al-lang" aria-label={m.public_language()} onclick={() => setLocale(otherLocale)}>
				{otherLocale.toUpperCase()}
			</button>
		{/snippet}

		{#snippet footer()}
			<nav class="al-legal" aria-label={m.public_nav_label()}>
				<a href={legalHref('ketentuan', lang)}>{m.auth_terms_link()}</a>
				<a href={legalHref('privasi', lang)}>{m.auth_terms_privacy_link()}</a>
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
		min-height: 30px;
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
