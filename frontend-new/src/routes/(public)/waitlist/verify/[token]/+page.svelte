<script lang="ts">
	import { enhance } from '$app/forms';
	import { CalendarPlus, Check, Copy, ExternalLink, Pencil, Share2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import { launchDateLabel } from '$lib/waitlist/launch';
	import { computeReferralQuest, formatLaunchTokens, rewardTokensForRank, whatsappShareUrl, xShareUrl, type QuestMilestoneId } from '$lib/waitlist/referrals';
	import AuraStage from '../../../_components/AuraStage.svelte';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	const locale = getLocale();
	const countTag = locale === 'en' ? 'en-GB' : 'id-ID';
	const date = $derived(launchDateLabel(data.status.launchDate, locale));
	const crewStrip: CrewId[] = ['nomi', 'koda', 'dana', 'kala'];

	let copied = $state<'idle' | 'copied' | 'failed'>('idle');
	let celebrateCopy = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | null = null;
	let nameOpen = $state(false);
	let nameDraft = $state('');
	let savingName = $state(false);
	let savedFlash = $state(false);
	let saveFailed = $state(false);
	let liveDisplayName = $state('');

	$effect.pre(() => {
		if (!savingName) {
			const nextName = form && 'displayName' in form && typeof form.displayName === 'string' ? form.displayName : data.displayName;
			liveDisplayName = nextName;
			if (!nameDraft) nameDraft = nextName;
		}
	});

	const heading = $derived(
		data.outcome === 'verified'
			? m.waitlist_verify_done_heading()
			: data.outcome === 'invalid'
				? m.waitlist_verify_invalid_heading()
				: m.waitlist_verify_failed_heading(),
	);
	const lead = $derived(
		data.outcome === 'verified'
			? m.waitlist_verify_done_body({ date })
			: data.outcome === 'invalid'
				? m.waitlist_verify_invalid_body()
				: m.waitlist_verify_failed_body(),
	);

	const shareText = $derived(m.waitlist_ref_share_text());
	const waHref = $derived(data.referralUrl ? whatsappShareUrl(data.referralUrl, shareText) : '');
	const xHref = $derived(data.referralUrl ? xShareUrl(data.referralUrl, shareText) : '');
	const rankText = $derived(data.rank ? `#${data.rank}` : '—');
	const rewardText = $derived(data.rewardTokens > 0 ? formatLaunchTokens(data.rewardTokens, locale) : '—');
	const participantsText = $derived(m.waitlist_board_builders({ count: data.totalParticipants.toLocaleString(countTag) }));

	const leaderboardRows = $derived(
		data.leaderboard.map((row) => (row.is_you && liveDisplayName ? { ...row, display_name: liveDisplayName } : row)),
	);

	const quest = $derived(
		computeReferralQuest({
			verifiedReferrals: data.verifiedReferrals,
			rank: data.rank,
			disqualified: data.disqualified,
			leaderboard: leaderboardRows,
		}),
	);

	const milestoneLabels: Record<QuestMilestoneId, () => string> = {
		confirmed: m.waitlist_quest_step_confirmed,
		first_invite: m.waitlist_quest_step_first,
		top10: m.waitlist_quest_step_top10,
		podium: m.waitlist_quest_step_podium,
	};

	const coachMessage = $derived.by(() => {
		const c = quest.coach;
		if (c.kind === 'disqualified') return m.waitlist_ref_disqualified();
		if (c.kind === 'leading') {
			const tokens = formatLaunchTokens(c.tokens, locale);
			return c.leadBy > 0
				? m.waitlist_quest_coach_leading({ lead: c.leadBy.toLocaleString(countTag), tokens })
				: m.waitlist_quest_coach_leading_tied({ tokens });
		}
		if (c.kind === 'solo_first') return m.waitlist_quest_coach_solo({ tokens: formatLaunchTokens(c.tokens, locale) });
		if (c.kind === 'chase') {
			return m.waitlist_quest_coach_chase({
				count: c.needed.toLocaleString(countTag),
				name: c.targetName,
				rank: String(c.targetRank),
				tokens: formatLaunchTokens(c.tokens, locale),
			});
		}
		if (c.kind === 'claim_open') {
			return m.waitlist_quest_coach_claim({ rank: String(c.targetRank), tokens: formatLaunchTokens(c.tokens, locale) });
		}
		return m.waitlist_quest_coach_enter({ count: c.needed.toLocaleString(countTag), tokens: formatLaunchTokens(c.tokens, locale) });
	});

	const podiumSlots = $derived([
		{
			rank: 2,
			agent: 'koda' as CrewId,
			place: m.waitlist_prizes_place_2(),
			tokens: formatLaunchTokens(rewardTokensForRank(2), locale),
			entry: leaderboardRows.find((r) => r.rank === 2) ?? null,
		},
		{
			rank: 1,
			agent: 'nomi' as CrewId,
			place: m.waitlist_prizes_place_1(),
			tokens: formatLaunchTokens(rewardTokensForRank(1), locale),
			entry: leaderboardRows.find((r) => r.rank === 1) ?? null,
		},
		{
			rank: 3,
			agent: 'dana' as CrewId,
			place: m.waitlist_prizes_place_3(),
			tokens: formatLaunchTokens(rewardTokensForRank(3), locale),
			entry: leaderboardRows.find((r) => r.rank === 3) ?? null,
		},
	]);

	const runnersUp = $derived(leaderboardRows.filter((r) => r.rank >= 4));
	const openTop10Slots = $derived(Math.max(0, 10 - Math.max(3, leaderboardRows.length)));

	async function copyReferralLink() {
		if (!data.referralUrl) return;
		if (copyTimer) clearTimeout(copyTimer);
		try {
			await navigator.clipboard.writeText(data.referralUrl);
			copied = 'copied';
			celebrateCopy = true;
			copyTimer = setTimeout(() => {
				copied = 'idle';
				celebrateCopy = false;
			}, 2200);
		} catch {
			copied = 'failed';
		}
	}

	async function shareNative() {
		if (!data.referralUrl) return;
		if (typeof navigator !== 'undefined' && navigator.share) {
			try {
				await navigator.share({ title: 'Nomi', text: shareText, url: data.referralUrl });
				return;
			} catch (err) {
				if (err instanceof DOMException && err.name === 'AbortError') return;
			}
		}
		await copyReferralLink();
	}
</script>

<svelte:head>
	<title>{m.waitlist_verify_title()}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

{#if data.outcome !== 'verified'}
	<section class="vf-hero vf-hero-only" aria-labelledby="vf-title">
		<div class="vf-col">
			<div class="vf-mark">
				<span class="vf-glow" data-nv-aura-halo aria-hidden="true"></span>
				<Mascot agent="nomi" size={96} mood="idle" />
			</div>
			<h1 id="vf-title" class="vf-h1">{heading}</h1>
			<p class="vf-lead">{lead}</p>
			<div class="vf-state-actions">
				{#if data.outcome === 'invalid'}
					<Button variant="primary" size="lg" href={`${data.waitlistHome}#join`}>
						<span>{m.waitlist_verify_rejoin()}</span>
					</Button>
				{:else}
					<Button variant="primary" size="lg" type="button" onclick={() => location.reload()}>
						<span>{m.waitlist_verify_retry()}</span>
					</Button>
				{/if}
			</div>
		</div>
	</section>
{:else}
	<section class="vf-hero" aria-labelledby="vf-title">
		<div class="vf-col">
			<div class="vf-mark" class:vf-mark-cheer={celebrateCopy}>
				<span class="vf-glow" data-nv-aura-halo aria-hidden="true"></span>
				<Mascot agent="nomi" size={96} mood="happy" />
			</div>
			{#if data.email}
				<p class="vf-email">
					<span class="vf-dot" aria-hidden="true"></span>
					<span>{data.email}</span>
				</p>
			{/if}
			<h1 id="vf-title" class="vf-h1">{heading}</h1>
			<p class="vf-lead">{lead}</p>

			{#if data.referralUrl}
				<div class="vf-share-bar">
					<div class="vf-copy-row">
						<label class="vf-sr-only" for="vf-ref-url">{m.waitlist_ref_link_label()}</label>
						<input
							id="vf-ref-url"
							class="vf-url-input"
							type="text"
							readonly
							value={data.referralUrl}
							onclick={(event) => event.currentTarget.select()}
						/>
						<Button variant="primary" size="lg" type="button" class="vf-copy-btn" onclick={copyReferralLink}>
							<Icon icon={copied === 'copied' ? Check : Copy} size={15} />
							<span>{copied === 'copied' ? m.waitlist_ref_copied() : m.waitlist_ref_copy()}</span>
						</Button>
					</div>

					<div class="vf-subbar">
						<div class="vf-pills">
							<a class="vf-pill-btn" href={waHref} target="_blank" rel="noopener noreferrer">
								<span>{m.waitlist_ref_share_wa()}</span>
								<Icon icon={ExternalLink} size={12} />
							</a>
							<a class="vf-pill-btn" href={xHref} target="_blank" rel="noopener noreferrer">
								<span>{m.waitlist_ref_share_x()}</span>
								<Icon icon={ExternalLink} size={12} />
							</a>
							<button type="button" class="vf-pill-btn" onclick={shareNative}>
								<Icon icon={Share2} size={12} />
								<span>{m.waitlist_ref_share_more()}</span>
							</button>
							<button
								type="button"
								class="vf-pill-btn"
								aria-expanded={nameOpen}
								aria-controls="vf-name-drawer"
								data-open={nameOpen ? '' : undefined}
								onclick={() => (nameOpen = !nameOpen)}
							>
								<Icon icon={Pencil} size={12} />
								<span>{m.waitlist_ref_edit_name()}</span>
							</button>
						</div>
						<span class="vf-subnote">{m.waitlist_ref_subtitle()}</span>
					</div>

					{#if copied === 'failed'}
						<p class="vf-feedback vf-feedback-warn" role="status">{m.waitlist_ref_copy_failed()}</p>
					{/if}

					{#if nameOpen}
						<form
							id="vf-name-drawer"
							class="vf-name-drawer"
							method="POST"
							action="?/saveName"
							use:enhance={() => {
								savingName = true;
								savedFlash = false;
								saveFailed = false;
								return async ({ result, update }) => {
									savingName = false;
									if (result.type === 'success' && result.data && 'displayName' in result.data && typeof result.data.displayName === 'string') {
										liveDisplayName = result.data.displayName;
										nameDraft = result.data.displayName;
										savedFlash = true;
									} else {
										saveFailed = true;
									}
									await update({ reset: false });
								};
							}}
						>
							<div class="vf-name-row">
								<Input
									name="display_name"
									label={m.waitlist_ref_name_label()}
									placeholder={m.waitlist_ref_name_placeholder()}
									maxlength={32}
									bind:value={nameDraft}
								/>
								<Button variant="secondary" size="md" type="submit" loading={savingName} class="vf-name-submit">
									<span>{m.waitlist_ref_name_save()}</span>
								</Button>
							</div>
							{#if savedFlash || (form && 'saved' in form && form.saved)}
								<p class="vf-feedback vf-feedback-ok" role="status">{m.waitlist_ref_name_saved()}</p>
							{:else if saveFailed || (form && 'saveError' in form && form.saveError)}
								<p class="vf-feedback vf-feedback-warn" role="alert">{m.waitlist_ref_name_error()}</p>
							{/if}
						</form>
					{/if}
				</div>
			{/if}
		</div>
	</section>

	<div class="vf-stage">
		<AuraStage>
			<section class="vf-window" aria-labelledby="vf-board-title">
				<header class="vf-window-bar">
					<div class="vf-window-title-group">
						<span class="vf-crew-pill" aria-hidden="true">
							{#each crewStrip as agent (agent)}
								<Mascot {agent} size={20} live={false} />
							{/each}
						</span>
						<div class="vf-window-titles">
							<h2 id="vf-board-title" class="vf-window-name">{m.waitlist_board_title()}</h2>
							<span class="vf-window-meta">{participantsText}</span>
						</div>
					</div>
					<span class="vf-pool-pill">{m.waitlist_ref_pool_pill()}</span>
				</header>

				<div class="vf-quest" aria-label={m.waitlist_quest_title()}>
					<div class="vf-quest-head">
						<span class="vf-quest-label">{m.waitlist_quest_title()}</span>
						<span class="vf-quest-count">{quest.unlockedCount} / {quest.milestones.length}</span>
					</div>
					<div class="vf-quest-track">
						<div class="vf-quest-rail" aria-hidden="true">
							<span class="vf-quest-fill" style:width={`${quest.progressPct}%`}></span>
						</div>
						<ol class="vf-quest-steps">
							{#each quest.milestones as step, index (step.id)}
								<li class="vf-step" data-unlocked={step.unlocked ? '' : undefined} data-current={index + 1 === quest.unlockedCount ? '' : undefined}>
									<span class="vf-step-avatar">
										<Mascot agent={step.agent} size={32} mood={step.unlocked ? 'happy' : 'idle'} live={index + 1 === quest.unlockedCount} />
										{#if step.unlocked}
											<span class="vf-step-check" aria-hidden="true"><Icon icon={Check} size={12} /></span>
										{/if}
									</span>
									<span class="vf-step-name">{milestoneLabels[step.id]()}</span>
								</li>
							{/each}
						</ol>
					</div>
					<p class="vf-coach" data-warn={data.disqualified ? '' : undefined} role="status">{coachMessage}</p>
				</div>

				<div class="vf-standing" aria-label={m.waitlist_ref_title()}>
					<div class="vf-metric">
						<span class="vf-metric-label">{m.waitlist_ref_stat_rank()}</span>
						<span class="vf-metric-value" data-accent={data.rank ? '' : undefined}>{rankText}</span>
						{#if !data.rank}
							<span class="vf-metric-hint">{m.waitlist_ref_stat_unranked()}</span>
						{/if}
					</div>
					<div class="vf-metric">
						<span class="vf-metric-label">{m.waitlist_ref_stat_verified()}</span>
						<span class="vf-metric-value">{data.verifiedReferrals.toLocaleString(countTag)}</span>
						{#if data.pendingReferrals > 0}
							<span class="vf-metric-hint">{m.waitlist_ref_stat_pending({ count: data.pendingReferrals.toLocaleString(countTag) })}</span>
						{/if}
					</div>
					<div class="vf-metric vf-metric-reward">
						<span class="vf-metric-label">{m.waitlist_ref_stat_reward()}</span>
						<span class="vf-metric-value" data-accent={data.rewardTokens > 0 ? '' : undefined}>{rewardText}</span>
						{#if data.rewardTokens <= 0}
							<span class="vf-metric-hint">{m.waitlist_ref_stat_no_reward()}</span>
						{/if}
					</div>
				</div>

				<div class="vf-podium" aria-label={m.waitlist_prizes_title()}>
					{#each podiumSlots as slot (slot.rank)}
						<article
							class="vf-podium-card"
							data-rank={slot.rank}
							data-you={slot.entry?.is_you ? '' : undefined}
							data-open-slot={!slot.entry ? '' : undefined}
						>
							<div class="vf-podium-top">
								<span class="vf-podium-rank" data-first={slot.rank === 1 ? '' : undefined}>#{slot.rank}</span>
								{#if slot.entry?.is_you}
									<Badge tone="accent">{m.waitlist_board_you()}</Badge>
								{:else}
									<span class="vf-podium-place">{slot.place}</span>
								{/if}
							</div>
							<div class="vf-podium-mascot">
								{#if slot.rank === 1}
									<span class="vf-podium-halo" data-nv-aura-halo aria-hidden="true"></span>
								{/if}
								<Mascot agent={slot.agent} size={32} mood={slot.entry ? 'happy' : 'idle'} live={slot.rank === 1 && Boolean(slot.entry)} />
							</div>
							{#if slot.entry}
								<p class="vf-podium-name">{slot.entry.display_name}</p>
								<p class="vf-podium-invites">
									{m.waitlist_board_invites_inline({ count: slot.entry.verified_referrals.toLocaleString(countTag) })}
								</p>
							{:else}
								<p class="vf-podium-name vf-podium-empty-name">{m.waitlist_podium_open()}</p>
								<p class="vf-podium-invites">{m.waitlist_podium_claim()}</p>
							{/if}
							<span class="vf-podium-tokens" data-first={slot.rank === 1 ? '' : undefined}>{slot.tokens}</span>
						</article>
					{/each}
				</div>

				<div class="vf-rest-bar">
					<span>{m.waitlist_board_rest_header({ tokens: formatLaunchTokens(2_000_000, locale) })}</span>
					{#if openTop10Slots > 0}
						<span class="vf-rest-open">{m.waitlist_board_open_slots({ count: String(openTop10Slots), tokens: formatLaunchTokens(2_000_000, locale) })}</span>
					{/if}
				</div>

				{#if runnersUp.length > 0}
					<ol class="vf-list">
						{#each runnersUp as entry (entry.rank)}
							<li class="vf-row" class:vf-row-you={entry.is_you}>
								<span class="vf-row-rank">{String(entry.rank).padStart(2, '0')}</span>
								<span class="vf-row-builder">
									<span class="vf-row-name-line">
										<span class="vf-row-name">{entry.display_name}</span>
										{#if entry.is_you}
											<Badge tone="accent">{m.waitlist_board_you()}</Badge>
										{/if}
									</span>
									<span class="vf-row-invites-mobile">
										{m.waitlist_board_invites_inline({ count: entry.verified_referrals.toLocaleString(countTag) })}
									</span>
								</span>
								<span class="vf-row-invites">
									{m.waitlist_board_invites_inline({ count: entry.verified_referrals.toLocaleString(countTag) })}
								</span>
								<span class="vf-row-reward">
									{formatLaunchTokens(entry.reward_tokens, locale)}
								</span>
							</li>
						{/each}
					</ol>
				{:else if leaderboardRows.length === 0}
					<div class="vf-empty">
						<p class="vf-empty-title">{m.waitlist_board_empty_title()}</p>
						<p class="vf-empty-body">{m.waitlist_board_empty_body()}</p>
					</div>
				{/if}

				<footer class="vf-window-foot">
					<span>{m.waitlist_prizes_footnote()}</span>
				</footer>
			</section>
		</AuraStage>
	</div>

	<footer class="vf-closing">
		<p class="vf-ceo-note">{m.waitlist_verify_ceo_note()}</p>
		<div class="vf-closing-links">
			<a class="vf-link" href="/manifesto">{m.waitlist_manifesto_link()}</a>
			<a class="vf-link" href="/waitlist/launch.ics" download>
				<Icon icon={CalendarPlus} size={14} />
				<span>{m.waitlist_joined_calendar()}</span>
			</a>
			<a class="vf-link" href={data.waitlistHome}>{m.waitlist_verify_back()}</a>
		</div>
	</footer>
{/if}

<style>
	.vf-hero,
	.vf-closing {
		width: var(--ps-column);
		margin-inline: auto;
	}

	.vf-hero {
		padding-top: clamp(40px, 9vh, 88px);
	}

	.vf-hero-only {
		padding-bottom: clamp(80px, 10vw, 128px);
	}

	.vf-col {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
	}

	.vf-col > * {
		animation: vf-rise 620ms var(--nv-ease-out) both;
	}

	.vf-col > :nth-child(2) {
		animation-delay: 60ms;
	}

	.vf-col > :nth-child(3) {
		animation-delay: 120ms;
	}

	.vf-col > :nth-child(4) {
		animation-delay: 180ms;
	}

	.vf-col > :nth-child(5) {
		animation-delay: 240ms;
	}

	.vf-mark {
		position: relative;
		display: inline-flex;
		margin-bottom: 24px;
		margin-inline-start: -6px;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.vf-mark-cheer {
		transform: translateY(-5px) scale(1.07);
	}

	.vf-glow {
		position: absolute;
		inset: -34px;
		z-index: -1;
		border-radius: var(--nv-r-pill);
		opacity: 0.4;
		pointer-events: none;
	}

	.vf-email {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		margin: 0 0 14px;
		padding: 5px 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-family: var(--nv-font-mono);
		font-size: 12.5px;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}

	.vf-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.vf-h1 {
		margin: 0;
		font-size: clamp(34px, 4.2vw, 46px);
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.035em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.vf-lead {
		max-width: 52ch;
		margin: 16px 0 0;
		color: var(--nv-text-2);
		font-size: clamp(17px, 1.4vw, 19px);
		line-height: 1.55;
		text-wrap: pretty;
	}

	.vf-state-actions {
		margin-top: 28px;
	}

	.vf-share-bar {
		width: 100%;
		margin-top: 28px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		container-type: inline-size;
	}

	.vf-sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.vf-copy-row {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 8px;
		align-items: stretch;
	}

	.vf-url-input {
		width: 100%;
		min-width: 0;
		min-height: 48px;
		padding: 0 14px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-family: var(--nv-font-mono);
		font-size: 14.5px;
		outline: none;
	}

	.vf-url-input:focus-visible {
		border-color: var(--nv-accent);
	}

	.vf-copy-row :global(.vf-copy-btn) {
		height: 48px;
		padding-inline: 20px;
		border-radius: var(--nv-r-md);
		font-size: 14.5px;
	}

	.vf-subbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px 16px;
		margin-top: 2px;
	}

	.vf-pills {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.vf-pill-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 32px;
		padding: 0 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font: inherit;
		font-size: 12.5px;
		font-weight: 500;
		line-height: 1;
		text-decoration: none;
		cursor: pointer;
		transition:
			background-color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.vf-pill-btn:hover,
	.vf-pill-btn[data-open] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.vf-subnote {
		color: var(--nv-text-3);
		font-size: 12.5px;
		line-height: 1.5;
	}

	.vf-name-drawer {
		padding: 14px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		display: flex;
		flex-direction: column;
		gap: 8px;
		animation: vf-rise 220ms var(--nv-ease-out) both;
	}

	.vf-name-row {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 10px;
		align-items: end;
	}

	.vf-name-row :global(.vf-name-submit) {
		height: 36px;
	}

	.vf-feedback {
		margin: 0;
		font-size: 13px;
		line-height: 1.45;
	}

	.vf-feedback-ok {
		color: var(--nv-accent-text);
	}

	.vf-feedback-warn {
		color: var(--nv-danger);
	}

	.vf-stage {
		margin-top: clamp(36px, 5vw, 56px);
		animation: vf-rise 720ms 260ms var(--nv-ease-out) both;
	}

	.vf-window {
		width: min(760px, 100%);
		margin-inline: auto;
		overflow: hidden;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		container-type: inline-size;
	}

	.vf-window-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 16px clamp(16px, 3vw, 28px);
		border-bottom: 1px solid var(--nv-border);
	}

	.vf-window-title-group {
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
	}

	.vf-crew-pill {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 5px 10px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		flex-shrink: 0;
	}

	.vf-window-titles {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.vf-window-name {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.vf-window-meta {
		color: var(--nv-text-3);
		font-size: 12.5px;
		line-height: 1.4;
		font-variant-numeric: tabular-nums;
	}

	.vf-pool-pill {
		display: inline-flex;
		align-items: center;
		padding: 4px 11px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-family: var(--nv-font-mono);
		font-size: 12px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.vf-quest {
		padding: 20px clamp(16px, 3vw, 28px);
		border-bottom: 1px solid var(--nv-border);
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.vf-quest-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.vf-quest-label {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.vf-quest-count {
		font-family: var(--nv-font-mono);
		font-size: 12px;
		font-weight: 600;
		color: var(--nv-accent-text);
		font-variant-numeric: tabular-nums;
	}

	.vf-quest-track {
		position: relative;
	}

	.vf-quest-rail {
		position: absolute;
		top: 22px;
		left: 12.5%;
		right: 12.5%;
		height: 3px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border);
		overflow: hidden;
	}

	.vf-quest-fill {
		display: block;
		height: 100%;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		transition: width var(--nv-dur-base) var(--nv-ease-out);
	}

	.vf-quest-steps {
		position: relative;
		z-index: 1;
		margin: 0;
		padding: 0;
		list-style: none;
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 8px;
	}

	.vf-step {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		text-align: center;
	}

	.vf-step-avatar {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 46px;
		height: 46px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		opacity: 0.45;
		filter: saturate(0.25);
		transition:
			opacity var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.vf-step[data-unlocked] .vf-step-avatar {
		opacity: 1;
		filter: none;
		border-color: color-mix(in oklab, var(--nv-accent) 42%, var(--nv-border));
	}

	.vf-step[data-current] .vf-step-avatar {
		background: var(--nv-accent-soft);
		border-color: var(--nv-accent);
	}

	.vf-step-check {
		position: absolute;
		right: -2px;
		bottom: -2px;
		width: 18px;
		height: 18px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		box-shadow: 0 0 0 2px var(--nv-surface);
	}

	.vf-step-name {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-3);
		line-height: 1.3;
	}

	.vf-step[data-unlocked] .vf-step-name {
		color: var(--nv-text);
	}

	.vf-coach {
		margin: 0;
		padding: 10px 14px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 26%, var(--nv-border));
		border-radius: var(--nv-r-md);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 500;
		line-height: 1.45;
	}

	.vf-coach[data-warn] {
		border-color: color-mix(in oklab, var(--nv-warn) 35%, var(--nv-border));
		background: var(--nv-warn-soft);
	}

	.vf-standing {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		border-bottom: 1px solid var(--nv-border);
	}

	.vf-metric {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 18px clamp(16px, 3vw, 28px);
		min-width: 0;
	}

	.vf-metric + .vf-metric {
		border-left: 1px solid var(--nv-border);
	}

	.vf-metric-label {
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-weight: 500;
	}

	.vf-metric-value {
		color: var(--nv-text);
		font-family: var(--nv-font-mono);
		font-size: clamp(20px, 2.4vw, 24px);
		font-weight: 600;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
		line-height: 1.2;
		overflow-wrap: anywhere;
	}

	.vf-metric-value[data-accent] {
		color: var(--nv-accent-text);
	}

	.vf-metric-hint {
		color: var(--nv-text-3);
		font-size: 12px;
		line-height: 1.4;
	}

	.vf-podium {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		align-items: end;
		gap: 12px;
		padding: 22px clamp(16px, 3vw, 28px);
		border-bottom: 1px solid var(--nv-border);
	}

	.vf-podium-card {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 16px 14px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		text-align: center;
		min-width: 0;
	}

	.vf-podium-card[data-rank='1'] {
		padding: 20px 14px;
		border-color: color-mix(in oklab, var(--nv-accent) 42%, var(--nv-border));
		background: color-mix(in oklab, var(--nv-accent-soft) 55%, var(--nv-surface));
	}

	.vf-podium-card[data-you] {
		border-color: var(--nv-accent);
	}

	.vf-podium-card[data-open-slot] {
		border-style: dashed;
		border-color: var(--nv-border-strong);
	}

	.vf-podium-top {
		width: 100%;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
	}

	.vf-podium-rank {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 2px 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-family: var(--nv-font-mono);
		font-size: 12px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.vf-podium-rank[data-first] {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.vf-podium-place {
		color: var(--nv-text-3);
		font-size: 11.5px;
		font-weight: 500;
	}

	.vf-podium-mascot {
		position: relative;
		display: inline-flex;
		margin-top: 6px;
		margin-bottom: 2px;
	}

	.vf-podium-halo {
		position: absolute;
		inset: -14px;
		z-index: 0;
		border-radius: var(--nv-r-pill);
		opacity: 0.45;
		pointer-events: none;
	}

	.vf-podium-mascot :global(svg) {
		position: relative;
		z-index: 1;
	}

	.vf-podium-name {
		margin: 0;
		max-width: 100%;
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.vf-podium-empty-name {
		color: var(--nv-text-2);
		font-weight: 500;
	}

	.vf-podium-invites {
		margin: 0;
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-variant-numeric: tabular-nums;
	}

	.vf-podium-tokens {
		margin-top: 4px;
		padding: 3px 10px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-family: var(--nv-font-mono);
		font-size: 12.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.vf-podium-tokens[data-first] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.vf-rest-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 6px 14px;
		padding: 11px clamp(16px, 3vw, 28px);
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-surface-2) 45%, var(--nv-surface));
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
	}

	.vf-rest-open {
		color: var(--nv-accent-text);
		font-family: var(--nv-font-mono);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.vf-empty {
		padding: 28px clamp(16px, 3vw, 28px);
		text-align: center;
	}

	.vf-empty-title {
		margin: 0;
		font-size: 15.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.vf-empty-body {
		margin: 6px auto 0;
		max-width: 44ch;
		color: var(--nv-text-2);
		font-size: 14px;
		line-height: 1.55;
	}

	.vf-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
	}

	.vf-row {
		display: grid;
		grid-template-columns: 36px minmax(0, 1fr) auto auto;
		align-items: center;
		gap: 14px;
		padding: 13px clamp(16px, 3vw, 28px);
		border-bottom: 1px solid var(--nv-border);
		font-size: 14.5px;
	}

	.vf-row:last-child {
		border-bottom: 0;
	}

	.vf-row-you {
		background: var(--nv-accent-soft);
		box-shadow: inset 3px 0 0 var(--nv-accent);
	}

	.vf-row-rank {
		color: var(--nv-text-3);
		font-family: var(--nv-font-mono);
		font-size: 13px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.vf-row-builder {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.vf-row-name-line {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.vf-row-name {
		font-weight: 500;
		color: var(--nv-text);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.vf-row-invites-mobile {
		display: none;
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-variant-numeric: tabular-nums;
	}

	.vf-row-invites {
		color: var(--nv-text-2);
		font-size: 13px;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.vf-row-reward {
		color: var(--nv-text-2);
		font-family: var(--nv-font-mono);
		font-size: 13.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		text-align: right;
		white-space: nowrap;
	}

	.vf-window-foot {
		padding: 13px clamp(16px, 3vw, 28px);
		border-top: 1px solid var(--nv-border);
		color: var(--nv-text-3);
		font-size: 12.5px;
		line-height: 1.5;
	}

	.vf-closing {
		margin-top: 28px;
		margin-bottom: clamp(72px, 10vw, 120px);
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.vf-ceo-note {
		margin: 0;
		color: var(--nv-text-2);
		font-size: 15px;
		line-height: 1.6;
	}

	.vf-closing-links {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px 18px;
	}

	.vf-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--nv-accent-text);
		font-size: 14.5px;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: color-mix(in oklab, currentColor 35%, transparent);
		text-decoration-thickness: 1.5px;
		text-underline-offset: 4px;
		transition: text-decoration-color var(--nv-dur-fast) ease;
	}

	.vf-link:hover {
		text-decoration-color: currentColor;
	}

	@container (max-width: 560px) {
		.vf-standing {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.vf-metric {
			padding: 16px;
		}

		.vf-metric-reward {
			grid-column: 1 / -1;
			border-left: 0;
			border-top: 1px solid var(--nv-border);
		}

		.vf-podium {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			align-items: stretch;
			gap: 10px;
		}

		.vf-podium-card[data-rank='1'] {
			grid-column: 1 / -1;
			order: -1;
		}

		.vf-row {
			grid-template-columns: 28px minmax(0, 1fr) auto;
			gap: 10px;
		}

		.vf-row-invites {
			display: none;
		}

		.vf-row-invites-mobile {
			display: block;
		}
	}

	@container (max-width: 440px) {
		.vf-copy-row,
		.vf-name-row {
			grid-template-columns: minmax(0, 1fr);
		}

		.vf-copy-row :global(.vf-copy-btn),
		.vf-name-row :global(.vf-name-submit) {
			width: 100%;
			min-height: 44px;
			height: auto;
		}

		.vf-subbar {
			flex-direction: column;
			align-items: flex-start;
		}

		.vf-quest-rail {
			display: none;
		}

		.vf-quest-steps {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 12px 8px;
		}
	}

	@keyframes vf-rise {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.vf-col > *,
		.vf-stage,
		.vf-name-drawer {
			animation: none;
		}

		.vf-mark,
		.vf-quest-fill,
		.vf-step-avatar {
			transition: none;
		}

		.vf-mark-cheer {
			transform: none;
		}
	}
</style>
