<script lang="ts">
	import { onMount } from 'svelte';
	import { Sparkles } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import { legalHref, legalLang } from '$lib/legal/links';
	import { isVideoSource } from '$lib/media/hls';
	import { daysUntil, launchDateLabel } from '$lib/waitlist/launch';
	import { getPublicThemeContext } from '$lib/waitlist/themeContext';
	import { trackHere } from '$lib/waitlist/track';
	import { parseLaunchVideo } from '$lib/waitlist/video';
	import CrewLineup from '../_components/CrewLineup.svelte';
	import JoinForm from '../_components/JoinForm.svelte';
	import LaunchVideoStage from '../_components/LaunchVideoStage.svelte';
	import ProductStage from '../_components/ProductStage.svelte';
	import WaitlistFaq from '../_components/WaitlistFaq.svelte';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	let building = $state('');

	$effect.pre(() => {
		if (form && 'values' in form && form.values) building = form.values.building;
	});

	const problem = $derived(form && 'problem' in form ? form.problem : null);
	const initialEmail = $derived(form && 'values' in form && form.values ? form.values.email : data.email);

	const locale = getLocale();
	const lang = legalLang(locale);
	const publicTheme = getPublicThemeContext();
	const activeTheme = $derived(publicTheme?.current ?? data.theme);
	const heroAssetUrl = $derived(
		data.launchVideo.fromHeroAsset || isVideoSource(data.status.heroAssetUrl) || Boolean(parseLaunchVideo({ url: data.status.heroAssetUrl }))
			? ''
			: data.status.heroAssetUrl,
	);
	const heroDesktopShot = $derived(`/waitlist/home-desktop-${activeTheme}-${lang}.webp`);
	const heroMobileShot = $derived(`/waitlist/home-mobile-${activeTheme}-${lang}.webp`);
	const date = $derived(launchDateLabel(data.status.launchDate, locale));
	const days = $derived(daysUntil(data.status.launchDate, new Date(data.now)));
	const lead = $derived(
		days > 1
			? m.waitlist_lead_days({ date, days: days.toLocaleString(locale === 'en' ? 'en-GB' : 'id-ID') })
			: days === 1
				? m.waitlist_lead_tomorrow({ date })
				: m.waitlist_lead_today({ date }),
	);

	const signers: CrewId[] = ['nomi', 'koda', 'dana', 'kala', 'sora', 'rena'];

	onMount(() => trackHere('view'));
</script>

<svelte:head>
	{#if !heroAssetUrl.trim()}
		<link rel="preload" as="image" href={heroDesktopShot} media="(min-width: 641px)" fetchpriority="high" />
		<link rel="preload" as="image" href={heroMobileShot} media="(max-width: 640px)" fetchpriority="high" />
	{/if}
</svelte:head>

<section class="wl-hero" id="join" aria-labelledby="wl-title">
	<div class="wl-col">
		<div class="wl-mark">
			<span class="wl-glow" data-nv-aura-halo aria-hidden="true"></span>
			<Mascot agent="nomi" size={96} />
		</div>
		{#if data.referrer}
			<p class="wl-invite" role="status">
				<Icon icon={Sparkles} size={14} />
				<span>{m.waitlist_invited_by({ name: data.referrer.displayName })}</span>
			</p>
		{/if}
		{#if data.fromAuth}
			<p class="wl-from" role="status">{m.waitlist_from_auth()}</p>
		{/if}
		<h1 id="wl-title" class="wl-h1">{m.waitlist_hero_title()}</h1>
		<p class="wl-lead">{lead}</p>
		<div class="wl-form">
			<JoinForm labelHidden open={data.status.open} closedMessage={data.status.closedMessage} email={initialEmail} refCode={data.refCode} {problem} turnstileSiteKey={data.turnstileSiteKey} theme={activeTheme} bind:building>
				{#snippet meta()}
					{m.waitlist_legal_note()}
					<a class="wl-legal-link" href={legalHref('ketentuan', lang)}>{m.public_footer_terms()}</a>
					{m.waitlist_legal_and()}
					<a class="wl-legal-link" href={legalHref('privasi', lang)}>{m.public_footer_privacy()}</a>.
				{/snippet}
			</JoinForm>
		</div>
	</div>
</section>

<div class="wl-stage wl-stage-first">
	<ProductStage view="home" theme={activeTheme} alt={m.waitlist_shot_home()} assetUrl={heroAssetUrl} priority />
</div>

<article class="wl-letter" aria-labelledby="wl-crew-title">
	<p class="wl-p wl-intro">{m.waitlist_intro()}</p>

	<h2 id="wl-crew-title" class="wl-h2">{m.waitlist_crew_title()}</h2>
	<p class="wl-p">{m.waitlist_crew_text()}</p>
</article>

<div class="wl-crew">
	<CrewLineup />
</div>

<article class="wl-letter" aria-labelledby="wl-steps-title">
	<h2 id="wl-steps-title" class="wl-h2">{m.waitlist_steps_title()}</h2>
	<p class="wl-p">{m.waitlist_steps_text()}</p>
</article>

<div class="wl-stage">
	{#if data.launchVideo.showStage}
		<LaunchVideoStage video={data.launchVideo.video} theme={activeTheme} onPlay={() => trackHere('cta_click')} />
	{:else}
		<ProductStage view="build" theme={activeTheme} alt={m.waitlist_shot_build()} />
	{/if}
</div>

<article class="wl-letter" aria-labelledby="wl-for-title">
	<h2 id="wl-for-title" class="wl-h2">{m.waitlist_for_title()}</h2>
	<p class="wl-p">{m.waitlist_for_text()}</p>

	<h2 class="wl-h2">{m.waitlist_yours_title()}</h2>
	<p class="wl-p">{m.waitlist_yours_text()}</p>

	<h2 class="wl-h2">{m.public_launch({ date })}</h2>
	<p class="wl-p">{m.waitlist_launch_text()}</p>

	<p class="wl-p wl-manifesto">
		{m.waitlist_manifesto_line()}
		<a class="wl-link" href="/manifesto" onclick={() => trackHere('cta_click')}>{m.waitlist_manifesto_link()}</a>
	</p>
</article>

{#if data.launchVideo.showStage}
	<div class="wl-stage" data-stage="build">
		<ProductStage view="build" theme={activeTheme} alt={m.waitlist_shot_build()} />
	</div>
{/if}

<WaitlistFaq {date} />

<section class="wl-letter wl-end" aria-label={m.waitlist_form_submit()}>
	<p class="wl-signoff">{m.waitlist_signoff({ date })}</p>
	<JoinForm variant="inline" labelHidden open={data.status.open} closedMessage={data.status.closedMessage} email={initialEmail} refCode={data.refCode} turnstileSiteKey={data.turnstileSiteKey} theme={activeTheme} />
	<p class="wl-signature">
		<span class="wl-signers" aria-hidden="true">
			{#each signers as agent (agent)}
				<span class="wl-signer"><Mascot {agent} size={20} live={false} /></span>
			{/each}
		</span>
		<span>{m.waitlist_signature()}</span>
	</p>
</section>

<style>
	.wl-hero,
	.wl-letter {
		width: var(--ps-column);
		margin-inline: auto;
	}

	.wl-hero {
		padding-top: clamp(40px, 9vh, 88px);
	}

	.wl-col {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
	}

	.wl-col > * {
		animation: wl-rise 620ms var(--nv-ease-out) both;
	}

	.wl-col > :nth-child(2) {
		animation-delay: 70ms;
	}

	.wl-col > :nth-child(3) {
		animation-delay: 140ms;
	}

	.wl-col > :nth-child(4) {
		animation-delay: 210ms;
	}

	.wl-col > :nth-child(5) {
		animation-delay: 280ms;
	}

	.wl-mark {
		position: relative;
		display: inline-flex;
		margin-bottom: 28px;
		margin-inline-start: -6px;
		animation-name: wl-pop;
	}

	.wl-glow {
		position: absolute;
		inset: -34px;
		z-index: -1;
		border-radius: var(--nv-r-pill);
		opacity: 0.4;
		pointer-events: none;
	}

	.wl-invite {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		margin: 0 0 14px;
		padding: 6px 12px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 28%, var(--nv-border));
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-accent-text);
		font-size: 13px;
		font-weight: 500;
		line-height: 1.3;
	}

	.wl-from {
		max-width: 56ch;
		margin: 0 0 20px;
		padding: 10px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid color-mix(in oklab, var(--nv-info) 30%, transparent);
		background: var(--nv-info-soft);
		font-size: 14px;
		line-height: 1.5;
	}

	.wl-h1 {
		margin: 0;
		font-size: clamp(34px, 4.2vw, 46px);
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.035em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.wl-lead {
		max-width: 52ch;
		margin: 16px 0 0;
		color: var(--nv-text-2);
		font-size: clamp(17px, 1.4vw, 19px);
		line-height: 1.55;
		text-wrap: pretty;
	}

	.wl-form {
		width: 100%;
		margin-top: 28px;
	}

	.wl-legal-link {
		color: var(--nv-text-2);
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.wl-legal-link:hover {
		color: var(--nv-text);
	}

	.wl-stage {
		margin-top: clamp(72px, 9vw, 112px);
	}

	.wl-stage-first {
		margin-top: clamp(40px, 5vw, 56px);
		animation: wl-rise 760ms 300ms var(--nv-ease-out) both;
	}

	.wl-letter {
		margin-top: clamp(64px, 8vw, 104px);
	}

	.wl-p {
		margin: 0;
		font-size: clamp(17px, 1.35vw, 19px);
		line-height: 1.65;
		text-wrap: pretty;
	}

	.wl-p + .wl-p {
		margin-top: 20px;
	}

	.wl-intro {
		font-size: clamp(19px, 1.7vw, 23px);
		line-height: 1.55;
		letter-spacing: -0.01em;
	}

	.wl-h2 {
		margin: 56px 0 8px;
		color: var(--nv-text-3);
		font-size: clamp(17px, 1.35vw, 19px);
		font-weight: 500;
		line-height: 1.5;
	}

	.wl-h2:first-child {
		margin-top: 0;
	}

	.wl-link {
		color: var(--nv-accent-text);
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: color-mix(in oklab, currentColor 35%, transparent);
		text-decoration-thickness: 1.5px;
		text-underline-offset: 4px;
		transition: text-decoration-color var(--nv-dur-fast) ease;
	}

	.wl-link:hover {
		text-decoration-color: currentColor;
	}

	.wl-manifesto {
		margin-top: 56px;
	}

	.wl-crew {
		margin-top: 48px;
	}

	.wl-end {
		display: flex;
		flex-direction: column;
		gap: 20px;
		margin-top: 72px;
		padding-bottom: clamp(80px, 10vw, 128px);
	}

	.wl-signoff {
		margin: 0;
		font-size: clamp(24px, 2.6vw, 30px);
		font-weight: 600;
		line-height: 1.2;
		letter-spacing: -0.025em;
	}

	.wl-signature {
		display: flex;
		align-items: center;
		gap: 12px;
		margin: 8px 0 0;
		color: var(--nv-text-2);
		font-size: 15px;
		font-weight: 500;
	}

	.wl-signers {
		display: inline-flex;
		flex-shrink: 0;
	}

	.wl-signer {
		display: inline-flex;
		padding: 2px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-bg);
	}

	.wl-signer + .wl-signer {
		margin-inline-start: -7px;
	}

	@keyframes wl-rise {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
	}

	@keyframes wl-pop {
		from {
			opacity: 0;
			transform: scale(0.82);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.wl-col > *,
		.wl-stage-first {
			animation: none;
		}
	}
</style>
