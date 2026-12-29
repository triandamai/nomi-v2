<script lang="ts">
	import { onMount } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import { CREW_LOOKS, FACE_EYES, SHAPE_VIEW, shapePath } from '$lib/ds/agents/shapes';
	import { launchDateLabel } from '$lib/waitlist/launch';
	import { getPublicThemeContext } from '$lib/waitlist/themeContext';
	import { trackHere } from '$lib/waitlist/track';
	import JoinForm from '../_components/JoinForm.svelte';
	import Book from './_components/Book.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const publicTheme = getPublicThemeContext();
	const activeTheme = $derived(publicTheme?.current ?? data.theme);
	const date = $derived(launchDateLabel(data.status.launchDate, getLocale()));

	const crew: { id: CrewId; name: string; role: string }[] = [
		{ id: 'nomi', name: 'Nomi', role: m.waitlist_crew_nomi_role() },
		{ id: 'koda', name: 'Koda', role: m.waitlist_crew_koda_role() },
		{ id: 'dana', name: 'Dana', role: m.waitlist_crew_dana_role() },
		{ id: 'kala', name: 'Kala', role: m.waitlist_crew_kala_role() },
		{ id: 'sora', name: 'Sora', role: m.waitlist_crew_sora_role() },
		{ id: 'rena', name: 'Rena', role: m.waitlist_crew_rena_role() },
	];

	const promises = [
		{ title: m.manifesto_pr1(), text: m.manifesto_pr1_text() },
		{ title: m.manifesto_pr2(), text: m.manifesto_pr2_text() },
		{ title: m.manifesto_pr3(), text: m.manifesto_pr3_text() },
		{ title: m.manifesto_pr4(), text: m.manifesto_pr4_text() },
		{ title: m.manifesto_pr5(), text: m.manifesto_pr5_text() },
	];

	const STAMP = 132;
	const RING = 49;
	const MARK = 1.3;
	const ring = `M ${STAMP / 2} ${STAMP / 2} m -${RING} 0 a ${RING} ${RING} 0 1 1 ${RING * 2} 0 a ${RING} ${RING} 0 1 1 -${RING * 2} 0`;
	const ringLength = Math.round(2 * Math.PI * RING);
	const markOffset = (STAMP - SHAPE_VIEW * MARK) / 2;
	const nomiShape = shapePath(CREW_LOOKS.nomi.shape);

	let armed = $state(false);

	onMount(() => {
		trackHere('manifesto_view');
		armed = !matchMedia('(prefers-reduced-motion: reduce)').matches;
	});
</script>

<article aria-labelledby="mf-title">
	<Book
		label={m.manifesto_book_label()}
		pages={[
			{ id: 'cover', cover: true, content: cover },
			{ id: 'opening', content: opening },
			{ id: 'statement', content: statement },
			{ id: 'why', content: why },
			{ id: 'answer', content: answer },
			{ id: 'promises', content: promisesFirst },
			{ id: 'promises-more', content: promisesMore },
			{ id: 'open', content: inPublic },
			{ id: 'launch', content: launch },
			{ id: 'closing', content: closing },
		]}
		end={reply}
	/>
</article>

{#snippet cover()}
	<div class="cv">
		<p class="cv-day">{m.manifesto_dateline()}</p>
		<svg class="cv-mark" viewBox="0 0 {SHAPE_VIEW} {SHAPE_VIEW}" aria-hidden="true">
			<path class="cv-mark-shape" d={nomiShape} />
			{#each FACE_EYES as eye, index (index)}
				<circle class="cv-mark-eye" cx={eye.cx} cy={eye.cy} r={eye.r} />
			{/each}
		</svg>
		<div class="cv-foot">
			<p class="cv-title">{m.manifesto_letterhead()}</p>
			<p class="cv-author">{m.manifesto_sign_name()}</p>
		</div>
	</div>
{/snippet}

{#snippet opening()}
	<p class="mf-letterhead">
		<span class="mf-letterhead-name">{m.manifesto_letterhead()}</span>
		<span>{m.manifesto_dateline()}</span>
	</p>
	<p class="mf-salutation">{m.manifesto_salutation()}</p>
	<h1 id="mf-title" class="mf-h1">{m.manifesto_p1()}</h1>
	<p class="mf-lead">{m.manifesto_p2()}</p>
{/snippet}

{#snippet statement()}
	<div class="mf-center">
		<p class="mf-statement">{m.manifesto_p3()}</p>
	</div>
{/snippet}

{#snippet why()}
	<h2 class="mf-h2">{m.manifesto_why()}</h2>
	<p class="mf-p">{m.manifesto_p4()}</p>
	<p class="mf-p">{m.manifesto_p5()}</p>
{/snippet}

{#snippet answer()}
	<div class="mf-spread">
		<p class="mf-answer">{m.manifesto_p6()}</p>
		<ul class="mf-crew">
			{#each crew as member (member.id)}
				<li class="mf-member">
					<Mascot agent={member.id} size={32} />
					<span class="mf-member-name">{member.name}</span>
					<span class="mf-member-role">{member.role}</span>
				</li>
			{/each}
		</ul>
	</div>
{/snippet}

{#snippet promisesFirst()}
	<h2 class="mf-h2">{m.manifesto_believe()}</h2>
	{@render promiseList(promises.slice(0, 2))}
{/snippet}

{#snippet promisesMore()}
	{@render promiseList(promises.slice(2))}
{/snippet}

{#snippet promiseList(items: { title: string; text: string }[])}
	<ul class="mf-promise-list">
		{#each items as item (item.title)}
			<li>
				<h3 class="mf-promise-title">{item.title}</h3>
				<p class="mf-promise-text">{item.text}</p>
			</li>
		{/each}
	</ul>
{/snippet}

{#snippet inPublic()}
	<h2 class="mf-h2">{m.manifesto_open()}</h2>
	<p class="mf-p">{m.manifesto_p7()}</p>
	<p class="mf-p">{m.manifesto_p8()}</p>
{/snippet}

{#snippet launch()}
	<div class="mf-center">
		<p class="mf-statement">{m.manifesto_p9({ date })}</p>
		<p class="mf-statement mf-quiet">{m.manifesto_p10()}</p>
	</div>
{/snippet}

{#snippet closing(shown: boolean)}
	<div class="mf-spread">
		<p class="mf-closing" lang="en">{m.manifesto_closing()}</p>
		<div class="mf-sign">
			<p class="mf-sign-text">
				<span class="mf-sign-name">{m.manifesto_sign_name()}</span>
				<span class="mf-sign-role">{m.manifesto_sign_role()}</span>
			</p>
			<svg
				class="mf-stamp"
				data-armed={armed ? '' : undefined}
				data-landed={shown ? '' : undefined}
				width={STAMP}
				height={STAMP}
				viewBox="0 0 {STAMP} {STAMP}"
				aria-hidden="true"
			>
				<defs>
					<path id="mf-stamp-ring" d={ring} />
					<filter id="mf-ink" x="-5%" y="-5%" width="110%" height="110%">
						<feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="7" result="grain" />
						<feColorMatrix in="grain" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 -1.5 1.55" result="speckle" />
						<feComposite in="SourceGraphic" in2="speckle" operator="in" result="inked" />
						<feTurbulence type="fractalNoise" baseFrequency="0.06" numOctaves="2" seed="3" result="warp" />
						<feDisplacementMap in="inked" in2="warp" scale="2.2" xChannelSelector="R" yChannelSelector="G" />
					</filter>
				</defs>
				<g filter="url(#mf-ink)">
					<circle class="mf-stamp-line" cx={STAMP / 2} cy={STAMP / 2} r="63" stroke-width="2.6" />
					<circle class="mf-stamp-line" cx={STAMP / 2} cy={STAMP / 2} r="44" stroke-width="1.2" />
					<text class="mf-stamp-text">
						<textPath href="#mf-stamp-ring" textLength={ringLength} lengthAdjust="spacing">{m.manifesto_stamp()}&nbsp;</textPath>
					</text>
					<g transform="translate({markOffset} {markOffset}) scale({MARK})">
						<path class="mf-stamp-ink" d={nomiShape} />
						{#each FACE_EYES as eye, index (index)}
							<circle class="mf-stamp-eye" cx={eye.cx} cy={eye.cy} r={eye.r} />
						{/each}
					</g>
				</g>
			</svg>
		</div>
	</div>
{/snippet}

{#snippet reply()}
	<h2 id="mf-join-title" class="mf-reply-title">{m.manifesto_join_title()}</h2>
	<p class="mf-reply-lead">{m.manifesto_join_lead({ date })}</p>
	<div class="mf-reply-form">
		<JoinForm variant="inline" labelHidden open={data.status.open} closedMessage={data.status.closedMessage} turnstileSiteKey={data.turnstileSiteKey} theme={activeTheme} />
	</div>
{/snippet}

<style>
	.cv {
		display: flex;
		height: 100%;
		flex-direction: column;
	}

	.cv-day {
		margin: 0;
		font-size: 0.8em;
		font-weight: 500;
		opacity: 0.82;
	}

	.cv-mark {
		width: 44%;
		margin: 14% 0 0 auto;
		overflow: visible;
		filter: drop-shadow(0 1px 0 color-mix(in oklch, var(--nv-accent) 62%, white));
	}

	.cv-mark-shape {
		fill: color-mix(in oklch, var(--nv-accent) 84%, black);
	}

	.cv-mark-eye {
		fill: var(--nv-accent);
	}

	.cv-foot {
		margin-top: auto;
	}

	.cv-title {
		margin: 0;
		font-size: 2.55em;
		font-weight: 650;
		line-height: 0.98;
		letter-spacing: -0.045em;
		text-wrap: balance;
	}

	.cv-author {
		margin: 0.7em 0 0;
		font-size: 0.95em;
		font-weight: 500;
		opacity: 0.86;
	}

	.mf-letterhead {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.2em 1em;
		margin: 0;
		padding-bottom: 0.75em;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text-3);
		font-size: 0.72em;
	}

	.mf-letterhead-name {
		color: var(--nv-text);
		font-weight: 600;
	}

	.mf-salutation {
		margin: 2em 0 0.6em;
		color: var(--nv-text-2);
	}

	.mf-h1 {
		margin: 0;
		font-size: 1.85em;
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.035em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.mf-lead {
		margin: 0.9em 0 0;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.mf-center {
		display: flex;
		height: 100%;
		flex-direction: column;
		justify-content: center;
		gap: 0.9em;
		padding-bottom: 8%;
	}

	.mf-spread {
		display: flex;
		height: 100%;
		flex-direction: column;
		justify-content: space-between;
		gap: 1.5em;
	}

	.mf-statement {
		margin: 0;
		font-size: 1.42em;
		font-weight: 500;
		line-height: 1.32;
		letter-spacing: -0.018em;
		text-wrap: pretty;
	}

	.mf-quiet {
		color: var(--nv-text-2);
	}

	.mf-h2 {
		margin: 0 0 1em;
		color: var(--nv-text-3);
		font-size: 1em;
		font-weight: 500;
	}

	.mf-p {
		margin: 0;
		text-wrap: pretty;
	}

	.mf-p + .mf-p {
		margin-top: 0.85em;
	}

	.mf-answer {
		margin: 0;
		font-size: 1.18em;
		line-height: 1.45;
		letter-spacing: -0.01em;
		text-wrap: pretty;
	}

	.mf-crew {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 1.1em 0.6em;
		margin: 0;
		padding: 1.1em 0 0;
		border-top: 1px solid var(--nv-border);
		list-style: none;
	}

	.mf-member {
		display: flex;
		min-width: 0;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.1em;
	}

	.mf-member-name {
		margin-top: 0.35em;
		font-size: 0.82em;
		font-weight: 600;
	}

	.mf-member-role {
		color: var(--nv-text-3);
		font-size: 0.74em;
		line-height: 1.3;
	}

	.mf-promise-list {
		display: flex;
		flex-direction: column;
		gap: 1.5em;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.mf-promise-title {
		margin: 0;
		font-size: 1.32em;
		font-weight: 600;
		line-height: 1.18;
		letter-spacing: -0.022em;
		text-wrap: balance;
	}

	.mf-promise-text {
		margin: 0.4em 0 0;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.mf-closing {
		margin: 0;
		padding-top: 12%;
		font-size: 2.05em;
		font-weight: 600;
		line-height: 1.06;
		letter-spacing: -0.035em;
		text-wrap: balance;
	}

	.mf-sign {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5em;
	}

	.mf-sign-text {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 0.1em;
		margin: 0;
	}

	.mf-sign-name {
		font-size: 1.25em;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.mf-sign-role {
		color: var(--nv-text-2);
		font-size: 0.8em;
	}

	.mf-stamp {
		flex-shrink: 0;
		width: 6.4em;
		height: 6.4em;
		color: var(--nv-accent-text);
		opacity: 0.88;
		transform: rotate(-12deg);
		transition:
			opacity 160ms ease-out 380ms,
			transform 460ms cubic-bezier(0.2, 0.9, 0.25, 1.35) 380ms;
	}

	.mf-stamp[data-armed]:not([data-landed]) {
		opacity: 0;
		transform: rotate(-4deg) scale(1.45);
		transition: none;
	}

	.mf-stamp-line {
		fill: none;
		stroke: currentColor;
	}

	.mf-stamp-text {
		fill: currentColor;
		font-size: 10.5px;
		font-weight: 700;
		text-transform: uppercase;
	}

	.mf-stamp-ink {
		fill: currentColor;
	}

	.mf-stamp-eye {
		fill: var(--nv-surface);
	}

	.mf-reply-title {
		margin: 0;
		font-size: 1.36em;
		font-weight: 600;
		line-height: 1.18;
		letter-spacing: -0.022em;
		text-wrap: balance;
	}

	.mf-reply-lead {
		margin: 0.5em 0 0;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.mf-reply-form {
		margin-top: 1.3em;
	}

	@media (prefers-reduced-motion: reduce) {
		.mf-stamp {
			transition: none;
		}
	}
</style>
