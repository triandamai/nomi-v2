<script lang="ts">
	import { ArrowLeft, ChevronRight, MessageSquare, Search } from '@lucide/svelte';
	import type { SessionSummary } from '$lib/adapters/api';
	import { getLocale } from '$lib/paraglide/runtime';
	import { clock as timeOf, dayKey, dayLabel } from '$lib/chat/dates';
	import { clock } from '$lib/clock';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	type Props = {
		title: string;
		sessions: SessionSummary[];
	};
	let { title, sessions }: Props = $props();

	const time = clock();
	const language = getLocale();
	let query = $state('');

	const today = $derived(dayKey(time.now, time.timeZone));

	const filtered = $derived.by(() => {
		const q = query.trim().toLowerCase();
		if (!q) return sessions;
		return sessions.filter((s) => {
			const hay = `${s.title ?? ''} ${s.external_ref_id ?? ''} ${s.last_message?.content ?? ''}`.toLowerCase();
			return hay.includes(q);
		});
	});

	function previewOf(session: SessionSummary): string {
		return (session.last_message?.content ?? '').replace(/^🧠\s*/, '').replace(/\s+/g, ' ').trim();
	}

	function timeLabel(session: SessionSummary): string {
		const at = session.last_message?.created_at ?? session.updated_at;
		return dayKey(at, time.timeZone) === today ? timeOf(at, time.timeZone) : dayLabel(at, language, time.now, time.timeZone);
	}
</script>

<div class="ssv-root" data-nv-scroll>
	<div class="ssv-inner">
		<div class="ssv-head-wrap">
			<a href="/chats" class="ssv-back">
				<Icon icon={ArrowLeft} size={14} />
				<span>Back to chats</span>
			</a>

			<header class="ssv-head">
				<div class="ssv-title-row">
					<h1 class="ssv-title">{title}</h1>
					<Badge tone="neutral">{sessions.length} {sessions.length === 1 ? 'sub-chat' : 'sub-chats'}</Badge>
				</div>
				<p class="ssv-sub">
					Visitor conversations grouped under this support key. Select a sub-chat to inspect the full thread.
				</p>
			</header>
		</div>

		{#if sessions.length > 0}
			<label class="ssv-search">
				<span class="ssv-search-ic" aria-hidden="true"><Icon icon={Search} size={15} /></span>
				<input
					type="search"
					bind:value={query}
					placeholder="Search visitor sessions or messages"
					aria-label="Search visitor sessions or messages"
					class="ssv-search-in"
				/>
			</label>
		{/if}

		{#if sessions.length === 0}
			<StateBanner
				kind="empty"
				title="No visitor sub-chats yet"
				detail="When visitors ask questions using this support key, each external session will appear here."
			/>
		{:else if filtered.length === 0}
			<StateBanner
				kind="empty"
				title="No matching sub-chats"
				detail="Try a different visitor ID, name, or message keyword."
			/>
		{:else}
			<ul class="ssv-list">
				{#each filtered as sub (sub.id)}
					{@const preview = previewOf(sub)}
					<li>
						<a href="/chat/{sub.id}?from=support" class="ssv-row">
							<span class="ssv-row-ic" aria-hidden="true">
								<Icon icon={MessageSquare} size={16} />
							</span>
							<div class="ssv-row-copy">
								<div class="ssv-row-top">
									<span class="ssv-row-name">{sub.title?.trim() || sub.external_ref_id || 'Visitor'}</span>
									{#if sub.external_ref_id && sub.title && !sub.title.includes(sub.external_ref_id)}
										<span class="ssv-row-ref">{sub.external_ref_id}</span>
									{/if}
								</div>
								{#if preview}
									<p class="ssv-row-preview">{preview}</p>
								{/if}
							</div>
							<span class="ssv-row-time">{timeLabel(sub)}</span>
							<span class="ssv-row-chev" aria-hidden="true"><Icon icon={ChevronRight} size={15} /></span>
						</a>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</div>

<style>
	.ssv-root {
		height: 100%;
		overflow-y: auto;
	}

	.ssv-inner {
		display: flex;
		width: 100%;
		max-width: 880px;
		margin-inline: auto;
		flex-direction: column;
		gap: 20px;
		padding: 24px 20px 48px;
	}

	.ssv-head-wrap {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.ssv-back {
		display: inline-flex;
		width: fit-content;
		align-items: center;
		gap: 6px;
		font-size: 13px;
		color: var(--nv-text-3);
		text-decoration: none;
	}

	.ssv-back:hover {
		color: var(--nv-text);
	}

	.ssv-head {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ssv-title-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.ssv-title {
		margin: 0;
		font-size: var(--nv-text-h1);
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.ssv-sub {
		margin: 0;
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.ssv-search {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 40px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ssv-search-ic {
		display: inline-flex;
		color: var(--nv-text-3);
	}

	.ssv-search-in {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
		outline: none;
	}

	.ssv-list {
		margin: 0;
		padding: 0;
		list-style: none;
		border-top: 1px solid var(--nv-border);
	}

	.ssv-list li {
		border-bottom: 1px solid var(--nv-border);
	}

	.ssv-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 13px 8px;
		color: var(--nv-text);
		text-decoration: none;
		border-radius: var(--nv-r-sm);
		transition: background var(--nv-dur-fast) ease;
	}

	.ssv-row:hover {
		background: var(--nv-surface);
	}

	.ssv-row-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
	}

	.ssv-row-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ssv-row-top {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.ssv-row-name {
		font-size: 14px;
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ssv-row-ref {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ssv-row-preview {
		margin: 0;
		font-size: 12.5px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ssv-row-time {
		flex-shrink: 0;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ssv-row-chev {
		display: inline-flex;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}
</style>
