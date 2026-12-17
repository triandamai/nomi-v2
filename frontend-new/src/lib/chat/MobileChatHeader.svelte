<script lang="ts">
	import { ArrowLeft, Ellipsis, Share } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { CrewId } from '$lib/ds/agents/crew';
	import type { AgentShapeName, AgentTone } from '$lib/ds/agents/shapes';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type MobileCrewMember = {
		agent: CrewId;
		shape?: AgentShapeName;
		tone?: AgentTone;
		name: string;
		role?: string;
	};

	type Props = {
		title: string;
		subtitle?: string;
		who?: { agent: CrewId; shape?: AgentShapeName; tone?: AgentTone; name: string };
		groupMembers?: MobileCrewMember[];
		working?: boolean;
		onback: () => void;
		onshare?: () => void;
		onmenu?: () => void;
		onGroupClick?: () => void;
		onManageCrew?: () => void;
	};

	let {
		title,
		subtitle,
		who,
		groupMembers = [],
		working = false,
		onback,
		onshare,
		onmenu,
		onGroupClick,
		onManageCrew,
	}: Props = $props();

	const isGroup = $derived(groupMembers.length > 1);
	const pillInteractive = $derived(Boolean((isGroup && onGroupClick) || (!isGroup && onManageCrew)));
	const pillTitle = $derived(isGroup ? title : (who?.name || title));
	const pillSub = $derived(
		subtitle?.trim() ||
			(working
				? 'Thinking…'
				: isGroup
					? `${groupMembers.length} crew`
					: 'Main chat'),
	);

	function onPillClick() {
		if (isGroup && onGroupClick) onGroupClick();
		else if (!isGroup && onManageCrew) onManageCrew();
	}
</script>

<header class="mch-bar">
	<div class="mch-left">
		<button type="button" class="mch-circle" aria-label={m.mobile_back()} onclick={onback}>
			<Icon icon={ArrowLeft} size={18} />
		</button>
	</div>

	<div class="mch-center">
		{#if pillInteractive}
			<button
				type="button"
				class="mch-pill mch-pill-btn"
				data-who
				aria-label={isGroup ? `${pillTitle}, view group members` : `${pillTitle}, edit crew`}
				onclick={onPillClick}
			>
				{#if isGroup}
					<span class="mch-stack" aria-hidden="true">
						{#each groupMembers.slice(0, 3) as member, idx (idx)}
							<span class="mch-stack-item">
								<Mascot
									agent={member.agent}
									shape={member.shape}
									tone={member.tone}
									size={20}
									live
									mood={working ? 'thinking' : 'idle'}
								/>
							</span>
						{/each}
					</span>
				{:else if who}
					<span class="mch-mascot">
						<Mascot
							agent={who.agent}
							shape={who.shape}
							tone={who.tone}
							size={20}
							live
							mood={working ? 'thinking' : 'idle'}
						/>
					</span>
				{/if}
				<span class="mch-copy">
					<h1 class="mch-name">{pillTitle}</h1>
					<span class="mch-sub">{pillSub}</span>
				</span>
			</button>
		{:else}
			<div class="mch-pill" data-who>
				{#if isGroup}
					<span class="mch-stack" aria-hidden="true">
						{#each groupMembers.slice(0, 3) as member, idx (idx)}
							<span class="mch-stack-item">
								<Mascot
									agent={member.agent}
									shape={member.shape}
									tone={member.tone}
									size={20}
									live
									mood={working ? 'thinking' : 'idle'}
								/>
							</span>
						{/each}
					</span>
				{:else if who}
					<span class="mch-mascot">
						<Mascot
							agent={who.agent}
							shape={who.shape}
							tone={who.tone}
							size={20}
							live
							mood={working ? 'thinking' : 'idle'}
						/>
					</span>
				{/if}
				<span class="mch-copy">
					<h1 class="mch-name">{pillTitle}</h1>
					<span class="mch-sub">{pillSub}</span>
				</span>
			</div>
		{/if}
	</div>

	<div class="mch-right">
		{#if onshare && onmenu}
			<div class="mch-capsule">
				<button type="button" class="mch-cap-btn mch-share-btn" aria-label={m.chat_share_whole()} onclick={onshare}>
					<Icon icon={Share} size={16} />
				</button>
				<span class="mch-cap-sep" aria-hidden="true"></span>
				<button type="button" class="mch-cap-btn" aria-label={m.chat_options()} onclick={onmenu}>
					<Icon icon={Ellipsis} size={18} />
				</button>
			</div>
		{:else if onmenu}
			<button type="button" class="mch-circle" aria-label={m.chat_options()} onclick={onmenu}>
				<Icon icon={Ellipsis} size={18} />
			</button>
		{:else}
			<span class="mch-spacer" aria-hidden="true"></span>
		{/if}
	</div>
</header>

<style>
	.mch-bar {
		position: absolute;
		top: 0;
		inset-inline: 0;
		z-index: 25;
		display: grid;
		grid-template-columns: minmax(42px, 1fr) minmax(0, auto) minmax(42px, 1fr);
		align-items: center;
		gap: 8px;
		padding: calc(10px + env(safe-area-inset-top, 0px)) 12px 16px;
		background: linear-gradient(
			to bottom,
			var(--nv-bg) 54%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
		pointer-events: none;
	}

	.mch-left,
	.mch-center,
	.mch-right {
		display: flex;
		align-items: center;
		min-width: 0;
	}

	.mch-left {
		justify-content: flex-start;
	}

	.mch-center {
		justify-content: center;
	}

	.mch-right {
		justify-content: flex-end;
	}

	.mch-circle,
	.mch-pill,
	.mch-capsule {
		pointer-events: auto;
	}

	.mch-circle {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 42px;
		height: 42px;
		flex-shrink: 0;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-sm);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.mch-circle:active {
		transform: scale(0.94);
	}

	.mch-capsule {
		display: inline-flex;
		align-items: center;
		height: 42px;
		padding: 0 3px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		box-shadow: var(--nv-shadow-sm);
	}

	.mch-cap-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border: 0;
		border-radius: 999px;
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.mch-cap-btn:active {
		background: var(--nv-surface-2);
		transform: scale(0.93);
	}

	.mch-cap-sep {
		width: 1px;
		height: 16px;
		background: var(--nv-border);
	}

	.mch-spacer {
		width: 42px;
		height: 42px;
		flex-shrink: 0;
	}

	.mch-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		max-width: 100%;
		min-height: 42px;
		padding: 5px 14px 5px 10px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 78%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 86%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		box-shadow: var(--nv-shadow-sm);
		color: var(--nv-text);
		text-align: left;
	}

	.mch-pill-btn {
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.mch-pill-btn:active {
		transform: scale(0.97);
		background: color-mix(in oklab, var(--nv-surface-2) 92%, transparent);
	}

	.mch-mascot {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.mch-copy {
		display: flex;
		flex-direction: column;
		min-width: 0;
		gap: 1px;
	}

	.mch-name {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 14px;
		font-weight: 600;
		line-height: 1.2;
		letter-spacing: -0.015em;
		color: var(--nv-text);
	}

	.mch-sub {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		line-height: 1.15;
		color: var(--nv-text-3);
	}

	.mch-stack {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
	}

	.mch-stack-item {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.mch-stack-item + .mch-stack-item {
		margin-left: -7px;
	}

	@media (max-width: 359px) {
		.mch-bar {
			padding-inline: 10px;
			gap: 6px;
		}

		.mch-circle,
		.mch-spacer {
			width: 38px;
			height: 38px;
		}

		.mch-capsule {
			height: 38px;
			padding: 0 2px;
		}

		.mch-share-btn,
		.mch-cap-sep {
			display: none;
		}

		.mch-cap-btn {
			width: 34px;
			height: 34px;
		}

		.mch-pill {
			min-height: 38px;
			padding: 4px 11px 4px 8px;
			gap: 6px;
		}

		.mch-name {
			font-size: 13.5px;
		}
	}
</style>
