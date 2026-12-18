<script lang="ts">
	import '$lib/landing/landing.css';
	import { enhance } from '$app/forms';
	import { CircleCheck, Link2Off, MailX } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale, setLocale, type Locale } from '$lib/paraglide/runtime';
	import Button from '$lib/ds/actions/Button.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import LandingNav from '$lib/landing/LandingNav.svelte';
	import LandingFooter from '$lib/landing/LandingFooter.svelte';
	import type { PageProps } from './$types';

	// Legal / Unsubscribe (Nomi.pen: Confirm P3p1FZ / LXm1w, Done R0icyS / UVfyV, Link doesn't work
	// KAgqI / m298tv; phone LUVal, m6j4d, c6MgLT and their light twins): the landing's nav and footer
	// around one 480 column, the icon, the mono eyebrow, the title, the line and the action. Light,
	// as the landing page is until its dark frames are built.

	let { data, form }: PageProps = $props();
	let sending = $state(false);

	const outcome = $derived(!data.valid ? 'invalid' : (form?.outcome ?? 'confirm'));
	const locale = getLocale();
	const languages = [
		{ locale: 'id', label: 'Bahasa Indonesia', current: locale === 'id' },
		{ locale: 'en', label: 'English', current: locale === 'en' },
	];
</script>

<svelte:head>
	<title>{m.unsubscribe_page_title()}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<div class="flex min-h-screen flex-col" data-landing data-theme="light">
	<LandingNav
		home={m.landing_home()}
		homeHref={data.home}
		label={m.landing_nav_label()}
		links={[]}
		signIn={data.waitlistActive ? undefined : { href: data.signIn, label: m.landing_sign_in() }}
		tryFree={data.waitlistActive ? { href: data.waitlist, label: m.waitlist_form_submit() } : { href: data.register, label: m.landing_try_free() }}
	/>
	<main class="flex flex-1 justify-center px-4 pt-14 pb-18 sm:px-12 sm:pt-40 sm:pb-50">
		<div class="flex w-full max-w-120 flex-col gap-4">
			{#if outcome === 'done'}
				<span class="text-accent"><Icon icon={CircleCheck} size={26} /></span>
			{:else if outcome === 'invalid'}
				<span class="text-warning"><Icon icon={Link2Off} size={26} /></span>
			{:else}
				<span class="text-text-2"><Icon icon={MailX} size={26} /></span>
			{/if}
			<p class="font-mono text-label tracking-label text-text-3 uppercase">{m.unsubscribe_eyebrow()}</p>
			<h1 class="unsubscribe-title text-text">
				{outcome === 'done' ? m.unsubscribe_done_title() : outcome === 'invalid' ? m.unsubscribe_invalid_title() : m.unsubscribe_confirm_title()}
			</h1>
			<p class="text-phone leading-normal text-text-2">
				{outcome === 'done' ? m.unsubscribe_done_text() : outcome === 'invalid' ? m.unsubscribe_invalid_text() : m.unsubscribe_confirm_text()}
			</p>
			{#if outcome === 'failed'}
				<p role="alert" class="text-ui text-danger">{m.unsubscribe_failed()}</p>
			{/if}
			<div class="flex items-center gap-4 pt-2">
				{#if outcome === 'done' || outcome === 'invalid'}
					<Button label={m.unsubscribe_open_notifications()} href={data.notifications} />
				{:else}
					<form
						method="POST"
						use:enhance={() => {
							sending = true;
							return async ({ update }) => {
								await update();
								sending = false;
							};
						}}
					>
						<Button type="submit" label={m.unsubscribe_button()} loading={sending} disabled={sending} />
					</form>
					<a href={data.home} class="text-ui text-text-3 hover:text-text-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus">{m.unsubscribe_keep()}</a>
				{/if}
			</div>
		</div>
	</main>
	<LandingFooter
		home={m.landing_home()}
		homeHref={data.home}
		navLabel={m.landing_footer_nav()}
		tagline={m.landing_footer_tagline()}
		columns={[]}
		legal={m.landing_footer_legal({ year: String(new Date().getFullYear()) })}
		languageLabel={m.landing_footer_language()}
		{languages}
		onlanguage={(next) => setLocale(next as Locale)}
	/>
</div>

<style>
	/* The pen's title: 44 / 1.08, −1.6 on a desktop; 32, −1 on a phone (no type token draws it). */
	.unsubscribe-title {
		font-size: 32px;
		line-height: 1.08;
		letter-spacing: -1px;
		font-weight: 500;
	}
	@media (min-width: 640px) {
		.unsubscribe-title {
			font-size: 44px;
			letter-spacing: -1.6px;
		}
	}
</style>
