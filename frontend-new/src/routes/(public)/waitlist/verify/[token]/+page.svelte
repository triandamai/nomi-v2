<script lang="ts">
	import { enhance } from '$app/forms';
	import { CalendarPlus, Check, Copy, ExternalLink, Pencil } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import { launchDateLabel } from '$lib/waitlist/launch';
	import { formatLaunchTokens, rewardTokensForRank, whatsappShareUrl, xShareUrl } from '$lib/waitlist/referrals';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	const locale = getLocale();
	const countTag = locale === 'en' ? 'en-GB' : 'id-ID';
	const date = $derived(launchDateLabel(data.status.launchDate, locale));
	const rowAgents: CrewId[] = ['sora', 'rena', 'kala', 'koda', 'dana', 'nomi', 'sora'];
	const runnerRanks = [4, 5, 6, 7, 8, 9, 10] as const;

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
			? m.waitlist_verify_done_body_plain({ date })
			: data.outcome === 'invalid'
				? m.waitlist_verify_invalid_body()
				: m.waitlist_verify_failed_body(),
	);

	const shareText = $derived(m.waitlist_ref_share_text());
	const waHref = $derived(data.referralUrl ? whatsappShareUrl(data.referralUrl, shareText) : '');
	const xHref = $derived(data.referralUrl ? xShareUrl(data.referralUrl, shareText) : '');

	const leaderboardRows = $derived(
		data.leaderboard.map((row) => (row.is_you && liveDisplayName ? { ...row, display_name: liveDisplayName } : row)),
	);

	function friendCountLabel(count: number): string {
		if (count === 1) return m.waitlist_board_friend_one();
		return m.waitlist_board_friends({ count: count.toLocaleString(countTag) });
	}

	const boardStatus = $derived.by(() => {
		if (data.disqualified) return '';
		if (data.rank && data.rewardTokens > 0) {
			return m.waitlist_board_status_reward({
				rank: String(data.rank),
				tokens: formatLaunchTokens(data.rewardTokens, locale),
			});
		}
		if (data.rank) {
			return m.waitlist_board_status_ranked({
				rank: String(data.rank),
				friends: friendCountLabel(data.verifiedReferrals),
			});
		}
		return m.waitlist_board_status_optional();
	});

	const podiumSlots = $derived([
		{
			rank: 1,
			agent: 'nomi' as CrewId,
			tokens: formatLaunchTokens(rewardTokensForRank(1), locale),
			entry: leaderboardRows.find((r) => r.rank === 1) ?? null,
		},
		{
			rank: 2,
			agent: 'koda' as CrewId,
			tokens: formatLaunchTokens(rewardTokensForRank(2), locale),
			entry: leaderboardRows.find((r) => r.rank === 2) ?? null,
		},
		{
			rank: 3,
			agent: 'dana' as CrewId,
			tokens: formatLaunchTokens(rewardTokensForRank(3), locale),
			entry: leaderboardRows.find((r) => r.rank === 3) ?? null,
		},
	]);

	const runnerRewardLabel = $derived(formatLaunchTokens(2_000_000, locale));
	const runnerSlots = $derived(
		runnerRanks.map((rank, idx) => ({
			rank,
			agent: rowAgents[idx % rowAgents.length],
			entry: leaderboardRows.find((r) => r.rank === rank) ?? null,
		})),
	);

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
</script>

<svelte:head>
	<title>{m.waitlist_verify_title()}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

{#if data.outcome !== 'verified'}
	<section class="vf-page vf-error" aria-labelledby="vf-title">
		<div class="vf-mark">
			<span class="vf-glow" data-nv-aura-halo aria-hidden="true"></span>
			<Mascot agent="nomi" size={96} mood="idle" />
		</div>
		<h1 id="vf-title" class="vf-h1">{heading}</h1>
		<p class="vf-lead">{lead}</p>
		<div class="vf-error-action">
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
	</section>
{:else}
	<div class="vf-page">
		<section class="vf-hero" aria-labelledby="vf-title">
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

			<nav class="vf-hero-links" aria-label={m.waitlist_verify_title()}>
				<a class="vf-link" href="/manifesto">{m.waitlist_manifesto_link()}</a>
				<a class="vf-link" href="/waitlist/launch.ics" download>
					<Icon icon={CalendarPlus} size={14} />
					<span>{m.waitlist_joined_calendar()}</span>
				</a>
			</nav>
		</section>

		{#if data.referralUrl}
			<section class="vf-campaign" aria-labelledby="vf-campaign-title">
				<p class="vf-eyebrow">{m.waitlist_ref_optional_eyebrow()}</p>
				<h2 id="vf-campaign-title" class="vf-h2">{m.waitlist_ref_campaign_heading()}</h2>
				<p class="vf-sub">{m.waitlist_ref_campaign_body()}</p>

				<div class="vf-share">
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

					<div class="vf-actions">
						<a class="vf-action-link" href={waHref} target="_blank" rel="noopener noreferrer">
							<span>{m.waitlist_ref_share_wa()}</span>
							<Icon icon={ExternalLink} size={12} />
						</a>
						<a class="vf-action-link" href={xHref} target="_blank" rel="noopener noreferrer">
							<span>{m.waitlist_ref_share_x()}</span>
							<Icon icon={ExternalLink} size={12} />
						</a>
						<button
							type="button"
							class="vf-action-link"
							aria-expanded={nameOpen}
							aria-controls="vf-name-panel"
							data-open={nameOpen ? '' : undefined}
							onclick={() => (nameOpen = !nameOpen)}
						>
							<Icon icon={Pencil} size={12} />
							<span>{m.waitlist_ref_edit_name()}</span>
						</button>
					</div>

					{#if copied === 'failed'}
						<p class="vf-note vf-note-warn" role="status">{m.waitlist_ref_copy_failed()}</p>
					{/if}

					{#if data.disqualified}
						<p class="vf-note vf-note-warn" role="status">{m.waitlist_ref_disqualified()}</p>
					{/if}

					{#if nameOpen}
						<form
							id="vf-name-panel"
							class="vf-name-panel"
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
								<p class="vf-note vf-note-ok" role="status">{m.waitlist_ref_name_saved()}</p>
							{:else if saveFailed || (form && 'saveError' in form && form.saveError)}
								<p class="vf-note vf-note-warn" role="alert">{m.waitlist_ref_name_error()}</p>
							{/if}
						</form>
					{/if}
				</div>

				<div class="vf-board" aria-labelledby="vf-board-title">
					<div class="vf-board-head">
						<h3 id="vf-board-title" class="vf-board-title">{m.waitlist_board_title()}</h3>
						{#if boardStatus}
							<p class="vf-board-status" data-accent={data.rank && data.rewardTokens > 0 ? '' : undefined}>
								{boardStatus}
							</p>
						{/if}
					</div>

					<div class="vf-podium" aria-label={m.waitlist_prizes_title()}>
						{#each podiumSlots as slot (slot.rank)}
							{@const isYou = Boolean(slot.entry?.is_you)}
							<article
								class="vf-top"
								data-rank={slot.rank}
								data-you={isYou ? '' : undefined}
								data-empty={!slot.entry ? '' : undefined}
							>
								<div class="vf-top-avatar" data-rank={slot.rank}>
									<Mascot agent={slot.agent} size={32} mood={slot.entry ? 'happy' : 'idle'} live={slot.rank === 1 && Boolean(slot.entry)} />
									<span class="vf-medal" data-rank={slot.rank}>{slot.rank}</span>
								</div>

								<div class="vf-top-info">
									{#if slot.entry}
										<div class="vf-top-name-row">
											<h4 class="vf-top-name">{slot.entry.display_name}</h4>
											{#if isYou}
												<Badge tone="accent">{m.waitlist_board_you()}</Badge>
											{/if}
										</div>
										<p class="vf-top-sub">{friendCountLabel(slot.entry.verified_referrals)}</p>
									{:else}
										<h4 class="vf-top-name vf-top-open">{m.waitlist_podium_open()}</h4>
										<p class="vf-top-sub">{m.waitlist_podium_claim()}</p>
									{/if}
								</div>

								<span class="vf-top-prize" data-first={slot.rank === 1 ? '' : undefined}>
									{slot.tokens}
								</span>
							</article>
						{/each}
					</div>

					{#if leaderboardRows.length > 0}
						<div class="vf-sheet">
							<div class="vf-head" aria-hidden="true">
								<span>#</span>
								<span>{m.waitlist_board_col_name()}</span>
								<span>{m.waitlist_board_col_friends()}</span>
								<span class="vf-end">{m.waitlist_board_col_prize()}</span>
							</div>
							<ol class="vf-rows">
								{#each runnerSlots as slot (slot.rank)}
									<li class="vf-row" class:vf-row-you={slot.entry?.is_you} class:vf-row-open={!slot.entry}>
										<span class="vf-r-rank">{slot.rank}</span>
										<span class="vf-r-person">
											<span class="vf-r-avatar" aria-hidden="true">
												<Mascot agent={slot.agent} size={20} live={false} />
											</span>
											{#if slot.entry}
												<span class="vf-r-meta">
													<span class="vf-r-name-row">
														<span class="vf-r-name">{slot.entry.display_name}</span>
														{#if slot.entry.is_you}
															<Badge tone="accent">{m.waitlist_board_you()}</Badge>
														{/if}
													</span>
													<span class="vf-r-mobile-sub">{friendCountLabel(slot.entry.verified_referrals)}</span>
												</span>
											{:else}
												<span class="vf-r-meta">
													<span class="vf-r-name vf-r-name-open">{m.waitlist_podium_open()}</span>
												</span>
											{/if}
										</span>
										<span class="vf-r-friends">
											{slot.entry ? slot.entry.verified_referrals.toLocaleString(countTag) : '—'}
										</span>
										<span class="vf-r-prize vf-end">
											{slot.entry ? formatLaunchTokens(slot.entry.reward_tokens, locale) : runnerRewardLabel}
										</span>
									</li>
								{/each}
							</ol>
						</div>
					{:else}
						<div class="vf-empty-band">
							<span class="vf-empty-rank">4–10</span>
							<span class="vf-empty-label">{m.waitlist_board_open_range()}</span>
							<span class="vf-empty-prize">{m.waitlist_board_each_reward({ tokens: runnerRewardLabel })}</span>
						</div>
					{/if}

					<p class="vf-footnote">{m.waitlist_board_footnote()}</p>
				</div>
			</section>
		{/if}
	</div>
{/if}

<style>
	.vf-page {
		width: var(--ps-column);
		margin-inline: auto;
		padding-top: clamp(40px, 8vh, 80px);
		padding-bottom: clamp(72px, 10vw, 112px);
		display: flex;
		flex-direction: column;
		container-type: inline-size;
	}

	.vf-error {
		align-items: flex-start;
	}

	.vf-error-action {
		margin-top: 24px;
	}

	.vf-hero {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
	}

	.vf-mark {
		position: relative;
		display: inline-flex;
		margin-bottom: 20px;
		margin-inline-start: -6px;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.vf-mark-cheer {
		transform: translateY(-4px) scale(1.06);
	}

	.vf-glow {
		position: absolute;
		inset: -30px;
		z-index: -1;
		border-radius: var(--nv-r-pill);
		opacity: 0.38;
		pointer-events: none;
	}

	.vf-email {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		max-width: 100%;
		margin: 0 0 14px;
		padding: 5px 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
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
		font-size: clamp(32px, 4.2vw, 42px);
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.035em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.vf-lead {
		max-width: 52ch;
		margin: 14px 0 0;
		color: var(--nv-text-2);
		font-size: clamp(16px, 1.35vw, 17.5px);
		line-height: 1.55;
		text-wrap: pretty;
	}

	.vf-hero-links {
		margin-top: 20px;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px 20px;
	}

	.vf-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 36px;
		color: var(--nv-accent-text);
		font-size: 14.5px;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: color-mix(in oklab, currentColor 35%, transparent);
		text-decoration-thickness: 1.5px;
		text-underline-offset: 4px;
		transition: text-decoration-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.vf-link:hover {
			text-decoration-color: currentColor;
		}
	}

	.vf-campaign {
		margin-top: clamp(48px, 7vw, 68px);
		display: flex;
		flex-direction: column;
	}

	.vf-eyebrow {
		margin: 0 0 8px;
		color: var(--nv-accent-text);
		font-size: 12.5px;
		font-weight: 600;
		letter-spacing: 0.01em;
	}

	.vf-h2 {
		margin: 0;
		font-size: clamp(22px, 2.5vw, 26px);
		font-weight: 600;
		line-height: 1.18;
		letter-spacing: -0.025em;
		text-wrap: balance;
	}

	.vf-sub {
		max-width: 54ch;
		margin: 8px 0 0;
		color: var(--nv-text-2);
		font-size: 15px;
		line-height: 1.55;
		text-wrap: pretty;
	}

	.vf-share {
		width: 100%;
		margin-top: 20px;
		display: flex;
		flex-direction: column;
		gap: 10px;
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
		font: inherit;
		font-size: 15px;
		outline: none;
		transition: border-color var(--nv-dur-fast) ease;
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

	.vf-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 12px;
		margin-inline-start: -8px;
	}

	.vf-action-link {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		min-height: 32px;
		padding: 0 8px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: 13.5px;
		font-weight: 500;
		text-decoration: none;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition:
			background-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.vf-action-link[data-open] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	@media (hover: hover) {
		.vf-action-link:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.vf-name-panel {
		padding: 14px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.vf-name-row {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 8px;
		align-items: end;
	}

	.vf-name-row :global(.vf-name-submit) {
		height: 36px;
		padding-inline: 14px;
	}

	.vf-note {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
	}

	.vf-note-ok {
		color: var(--nv-accent-text);
	}

	.vf-note-warn {
		color: var(--nv-warn);
	}

	.vf-board {
		margin-top: 32px;
		display: flex;
		flex-direction: column;
	}

	.vf-board-head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 6px 16px;
	}

	.vf-board-title {
		margin: 0;
		font-size: 16px;
		font-weight: 600;
		letter-spacing: -0.015em;
	}

	.vf-board-status {
		margin: 0;
		color: var(--nv-text-3);
		font-size: 13.5px;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
	}

	.vf-board-status[data-accent] {
		color: var(--nv-accent-text);
	}

	.vf-podium {
		margin-top: 14px;
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}

	.vf-top {
		padding: 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		grid-template-areas:
			'avatar prize'
			'info info';
		align-items: start;
		row-gap: 14px;
		column-gap: 8px;
		min-width: 0;
	}

	.vf-top[data-you] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
		background: color-mix(in oklab, var(--nv-accent) 3%, var(--nv-surface));
	}

	.vf-top[data-empty] {
		border-style: dashed;
		background: transparent;
	}

	.vf-top-avatar {
		grid-area: avatar;
		position: relative;
		width: 44px;
		height: 44px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.vf-top-avatar[data-rank='1'] {
		background: color-mix(in oklab, var(--nv-accent) 12%, var(--nv-surface));
	}

	.vf-medal {
		position: absolute;
		inset-block-end: -2px;
		inset-inline-end: -2px;
		width: 18px;
		height: 18px;
		border-radius: var(--nv-r-pill);
		border: 2px solid var(--nv-surface);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 10.5px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		line-height: 1;
	}

	.vf-medal[data-rank='1'] {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.vf-top-prize {
		grid-area: prize;
		justify-self: end;
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		line-height: 1.3;
		white-space: nowrap;
		padding-top: 2px;
	}

	.vf-top-prize[data-first] {
		color: var(--nv-accent-text);
	}

	.vf-top-info {
		grid-area: info;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.vf-top-name-row {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.vf-top-name {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		letter-spacing: -0.015em;
		line-height: 1.3;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.vf-top-open {
		color: var(--nv-text-2);
		font-weight: 500;
	}

	.vf-top-sub {
		margin: 0;
		color: var(--nv-text-2);
		font-size: 13px;
		font-variant-numeric: tabular-nums;
		line-height: 1.4;
	}

	.vf-sheet {
		margin-top: 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.vf-head,
	.vf-row {
		display: grid;
		grid-template-columns: 32px minmax(0, 1fr) 84px 108px;
		align-items: center;
		gap: 12px;
		padding-inline: 18px;
	}

	.vf-head {
		padding-block: 11px;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
	}

	.vf-rows {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.vf-row {
		min-height: 52px;
		padding-block: 10px;
		border-bottom: 1px solid var(--nv-border);
	}

	.vf-row:last-child {
		border-bottom: 0;
	}

	.vf-row-you {
		background: color-mix(in oklab, var(--nv-accent) 7%, var(--nv-surface));
	}

	.vf-row-open {
		opacity: 0.65;
	}

	.vf-r-rank {
		color: var(--nv-text-3);
		font-size: 13.5px;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
	}

	.vf-row-you .vf-r-rank {
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.vf-r-person {
		display: flex;
		align-items: center;
		gap: 10px;
		min-width: 0;
	}

	.vf-r-avatar {
		width: 30px;
		height: 30px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.vf-r-meta {
		display: flex;
		flex-direction: column;
		gap: 1px;
		min-width: 0;
	}

	.vf-r-name-row {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.vf-r-name {
		font-size: 14.5px;
		font-weight: 500;
		color: var(--nv-text);
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.vf-r-name-open {
		color: var(--nv-text-3);
		font-weight: 400;
	}

	.vf-row-you .vf-r-name {
		font-weight: 600;
	}

	.vf-r-mobile-sub {
		display: none;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-variant-numeric: tabular-nums;
	}

	.vf-r-friends {
		color: var(--nv-text-2);
		font-size: 14px;
		font-variant-numeric: tabular-nums;
	}

	.vf-r-prize {
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.vf-end {
		text-align: end;
	}

	.vf-empty-band {
		margin-top: 12px;
		padding: 14px 18px;
		border: 1px dashed var(--nv-border);
		border-radius: var(--nv-r-lg);
		display: flex;
		align-items: center;
		gap: 14px;
	}

	.vf-empty-rank {
		color: var(--nv-text-3);
		font-size: 13px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.vf-empty-label {
		color: var(--nv-text-2);
		font-size: 14px;
		min-width: 0;
		flex: 1;
	}

	.vf-empty-prize {
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.vf-footnote {
		margin: 12px 0 0;
		color: var(--nv-text-3);
		font-size: 12.5px;
		line-height: 1.5;
		text-wrap: pretty;
	}

	@container (max-width: 560px) {
		.vf-board-head {
			flex-direction: column;
			align-items: flex-start;
			gap: 4px;
		}

		.vf-podium {
			grid-template-columns: minmax(0, 1fr);
			gap: 10px;
		}

		.vf-top {
			padding: 14px 16px;
			grid-template-columns: auto minmax(0, 1fr) auto;
			grid-template-areas: 'avatar info prize';
			align-items: center;
			row-gap: 0;
			column-gap: 12px;
		}

		.vf-top-prize {
			padding-top: 0;
		}

		.vf-head {
			display: none;
		}

		.vf-row {
			grid-template-columns: 24px minmax(0, 1fr) auto;
			gap: 10px;
			padding-inline: 14px;
		}

		.vf-r-friends {
			display: none;
		}

		.vf-r-mobile-sub {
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
		}
	}

	@container (max-width: 340px) {
		.vf-top {
			padding: 12px 14px;
			column-gap: 10px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.vf-mark,
		.vf-url-input,
		.vf-action-link,
		.vf-link {
			transition: none;
		}

		.vf-mark-cheer {
			transform: none;
		}
	}
</style>
