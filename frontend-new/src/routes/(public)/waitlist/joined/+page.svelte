<script lang="ts">
	import { onMount } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { CalendarPlus, ExternalLink, Share2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import { googleCalendarUrl } from '$lib/waitlist/calendar';
	import { daysUntil, launchDateLabel } from '$lib/waitlist/launch';
	import AuraStage from '../../_components/AuraStage.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const locale = getLocale();
	const count = (value: number) => value.toLocaleString(locale === 'en' ? 'en-GB' : 'id-ID');

	const date = $derived(launchDateLabel(data.status.launchDate, locale));
	const days = $derived(daysUntil(data.status.launchDate, new Date(data.now)));
	const building = $derived(data.building.length > 90 ? `${data.building.slice(0, 89).trimEnd()}…` : data.building);
	const shareBase = $derived(`${data.origin}${data.waitlistHome}`);
	const shareUrl = $derived(`${shareBase}?utm_source=share`);
	const googleUrl = $derived(
		googleCalendarUrl({ date: data.status.launchDate, title: m.waitlist_calendar_title(), details: m.waitlist_calendar_details(), url: shareBase }),
	);

	const kala = $derived(
		days > 1 ? m.waitlist_joined_kala_days({ date, days: count(days) }) : days === 1 ? m.waitlist_joined_kala_tomorrow({ date }) : m.waitlist_joined_kala_today({ date }),
	);

	const messages: { agent: CrewId; name: string; role: string; text: string }[] = $derived([
		{ agent: 'nomi', name: 'Nomi', role: m.waitlist_crew_nomi_role(), text: m.waitlist_joined_nomi() },
		{ agent: 'kala', name: 'Kala', role: m.waitlist_crew_kala_role(), text: kala },
		{ agent: 'koda', name: 'Koda', role: m.waitlist_crew_koda_role(), text: building ? m.waitlist_joined_koda_building({ building }) : m.waitlist_joined_koda() },
		{ agent: 'rena', name: 'Rena', role: m.waitlist_crew_rena_role(), text: m.waitlist_joined_rena() },
		{ agent: 'sora', name: 'Sora', role: m.waitlist_crew_sora_role(), text: m.waitlist_joined_sora() },
		{ agent: 'dana', name: 'Dana', role: m.waitlist_crew_dana_role(), text: m.waitlist_joined_dana() },
	]);

	const cheering = new SvelteSet<CrewId>();
	let shared = $state<'idle' | 'copied' | 'failed'>('idle');

	async function share() {
		if (navigator.share) {
			try {
				await navigator.share({ title: 'Nomi', text: m.waitlist_joined_share_text(), url: shareUrl });
				return;
			} catch (error) {
				if (error instanceof DOMException && error.name === 'AbortError') return;
			}
		}
		try {
			await navigator.clipboard.writeText(shareUrl);
			shared = 'copied';
		} catch {
			shared = 'failed';
		}
	}

	onMount(() => {
		if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
		const timers = messages.flatMap((message, index) => {
			const lands = 240 + index * 420;
			return [setTimeout(() => cheering.add(message.agent), lands), setTimeout(() => cheering.delete(message.agent), lands + 1500)];
		});
		return () => timers.forEach(clearTimeout);
	});
</script>

<svelte:head>
	<title>{m.waitlist_joined_title()}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<section class="jn-hero" aria-labelledby="jn-title">
	<h1 id="jn-title" class="jn-h1">{m.waitlist_joined_heading()}</h1>
	<p class="jn-lead">{m.waitlist_joined_lead()}</p>
</section>

<div class="jn-stage">
	<AuraStage>
		<section class="jn-window" aria-labelledby="jn-group">
			<header class="jn-bar">
				<span class="jn-faces" aria-hidden="true">
					{#each messages as message (message.agent)}
						<span class="jn-face"><Mascot agent={message.agent} size={20} live={false} /></span>
					{/each}
				</span>
				<span class="jn-group">
					<span id="jn-group" class="jn-group-name">{m.waitlist_signature()}</span>
					<span class="jn-group-count">{m.waitlist_joined_members({ count: messages.length })}</span>
				</span>
			</header>

			<ol class="jn-thread">
				<li class="jn-system">{m.waitlist_joined_system({ email: data.email })}</li>
				{#each messages as message, index (message.agent)}
					<li class="jn-message" style:--i={index}>
						<div class="jn-head">
							<Mascot agent={message.agent} size={32} mood={cheering.has(message.agent) ? 'happy' : 'idle'} />
							<span class="jn-name">{message.name}</span>
							<span class="jn-role">{message.role}</span>
						</div>
						<p class="jn-text">{message.text}</p>
						{#if message.agent === 'kala' && days > 0}
							<div class="jn-actions">
								<a class="jn-action" data-primary href="/waitlist/launch.ics" download>
									<Icon icon={CalendarPlus} size={15} />
									<span>{m.waitlist_joined_calendar()}</span>
								</a>
								<a class="jn-action" href={googleUrl} target="_blank" rel="noopener noreferrer">
									<span>{m.waitlist_joined_google()}</span>
									<Icon icon={ExternalLink} size={13} />
								</a>
							</div>
						{:else if message.agent === 'rena'}
							<div class="jn-actions">
								<a class="jn-action" href="/manifesto">{m.waitlist_manifesto_link()}</a>
							</div>
						{:else if message.agent === 'sora'}
							<div class="jn-actions">
								<button type="button" class="jn-action" onclick={share}>
									<Icon icon={Share2} size={15} />
									<span>{m.waitlist_joined_share()}</span>
								</button>
							</div>
							<p class="jn-status" role="status">
								{#if shared === 'copied'}
									{m.waitlist_joined_copied()}
								{:else if shared === 'failed'}
									{m.waitlist_joined_copy_failed({ url: shareUrl })}
								{/if}
							</p>
						{/if}
					</li>
				{/each}
			</ol>
		</section>
	</AuraStage>
</div>

<p class="jn-wrong">
	{m.waitlist_joined_wrong()}
	<a class="jn-link" href={`${data.waitlistHome}#join`}>{m.waitlist_joined_again()}</a>
</p>

<style>
	.jn-hero,
	.jn-wrong {
		width: var(--ps-column);
		margin-inline: auto;
	}

	.jn-hero {
		padding-top: clamp(40px, 9vh, 88px);
	}

	.jn-hero > * {
		animation: jn-rise 620ms var(--nv-ease-out) both;
	}

	.jn-hero > :nth-child(2) {
		animation-delay: 80ms;
	}

	.jn-h1 {
		margin: 0;
		font-size: clamp(34px, 4.2vw, 46px);
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.035em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.jn-lead {
		max-width: 52ch;
		margin: 16px 0 0;
		color: var(--nv-text-2);
		font-size: clamp(17px, 1.4vw, 19px);
		line-height: 1.55;
		text-wrap: pretty;
	}

	.jn-stage {
		margin-top: clamp(32px, 4vw, 48px);
	}

	.jn-window {
		width: min(760px, 100%);
		margin-inline: auto;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
	}

	.jn-bar {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 14px clamp(16px, 3vw, 24px);
		border-bottom: 1px solid var(--nv-border);
	}

	.jn-faces {
		display: inline-flex;
		flex-shrink: 0;
	}

	.jn-face {
		display: inline-flex;
		padding: 2px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
	}

	.jn-face + .jn-face {
		margin-inline-start: -7px;
	}

	.jn-group {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.jn-group-name {
		font-size: 15px;
		font-weight: 600;
	}

	.jn-group-count {
		color: var(--nv-text-3);
		font-size: 13px;
	}

	.jn-thread {
		display: flex;
		flex-direction: column;
		gap: 24px;
		margin: 0;
		padding: clamp(20px, 3.4vw, 32px) clamp(16px, 3.4vw, 32px) clamp(24px, 4vw, 36px);
		list-style: none;
	}

	.jn-system {
		align-self: center;
		max-width: 100%;
		padding: 6px 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 13px;
		line-height: 1.4;
		text-align: center;
		overflow-wrap: anywhere;
		animation: jn-in 360ms 80ms var(--nv-ease-out) both;
	}

	.jn-message {
		display: flex;
		flex-direction: column;
		gap: 8px;
		animation: jn-in 440ms var(--nv-ease-out) both;
		animation-delay: calc(var(--i) * 420ms + 240ms);
	}

	.jn-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.jn-name {
		font-size: 15px;
		font-weight: 600;
	}

	.jn-role {
		padding: 1px 7px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
	}

	.jn-text,
	.jn-actions,
	.jn-status {
		padding-inline-start: 40px;
	}

	.jn-text {
		max-width: calc(60ch + 40px);
		margin: 0;
		font-size: 16px;
		line-height: 1.6;
		text-wrap: pretty;
		overflow-wrap: anywhere;
	}

	.jn-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-top: 4px;
	}

	.jn-action {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		min-height: 40px;
		padding-inline: 14px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text);
		font: inherit;
		font-size: 14px;
		font-weight: 600;
		text-decoration: none;
		cursor: pointer;
		transition:
			background-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.jn-action:hover {
		background: var(--nv-surface-hover);
	}

	.jn-action:active {
		transform: translateY(1px);
	}

	.jn-action[data-primary] {
		border-color: transparent;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.jn-action[data-primary]:hover {
		background: color-mix(in oklab, var(--nv-accent) 88%, var(--nv-text));
	}

	.jn-status {
		margin: 0;
		color: var(--nv-text-2);
		font-size: 13.5px;
		line-height: 1.5;
		overflow-wrap: anywhere;
	}

	.jn-wrong {
		margin-top: 28px;
		margin-bottom: clamp(80px, 10vw, 128px);
		color: var(--nv-text-2);
		font-size: 15px;
		line-height: 1.6;
	}

	.jn-link {
		color: var(--nv-accent-text);
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: color-mix(in oklab, currentColor 35%, transparent);
		text-decoration-thickness: 1.5px;
		text-underline-offset: 4px;
		transition: text-decoration-color var(--nv-dur-fast) ease;
	}

	.jn-link:hover {
		text-decoration-color: currentColor;
	}

	@keyframes jn-rise {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
	}

	@keyframes jn-in {
		from {
			opacity: 0;
			transform: translateY(8px);
		}
	}

	@media (max-width: 640px) {
		.jn-text,
		.jn-actions,
		.jn-status {
			padding-inline-start: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.jn-hero > *,
		.jn-system,
		.jn-message {
			animation: none;
		}
	}
</style>
