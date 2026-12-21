<script lang="ts">
	import { Eye, Users } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '../primitives/Badge.svelte';
	import Popover from '../primitives/Popover.svelte';

	export type PresenceTone = 'teal' | 'orange' | 'violet' | 'blue' | 'plain';
	export type PresenceDisplay = 'all' | 'avatars' | 'banner';

	export type PresenceMember = {
		id: string;
		name: string;
		initials: string;
		where?: string;
		tone?: PresenceTone;
		online?: boolean;
		self?: boolean;
	};

	type Props = {
		members: PresenceMember[];
		maxVisible?: number;
		followingId?: string | null;
		display?: PresenceDisplay;
		ariaLabel?: string;
		menuLabel?: string;
		followLabel?: string;
		followingLabel?: string;
		stopFollowingLabel?: string;
		youLabel?: string;
		emptyLabel?: string;
		onFollow?: (memberId: string) => void;
		onStopFollow?: () => void;
		class?: string;
	};

	let {
		members,
		maxVisible = 4,
		followingId = null,
		display = 'all',
		ariaLabel,
		menuLabel = 'Who is here',
		followLabel = 'Follow',
		followingLabel = 'Following',
		stopFollowingLabel = 'Stop following',
		youLabel = 'You',
		emptyLabel,
		onFollow,
		onStopFollow,
		class: className = '',
	}: Props = $props();

	let open = $state(false);

	const visible = $derived(members.slice(0, Math.max(1, maxVisible)));
	const overflow = $derived(Math.max(0, members.length - visible.length));
	const followingMember = $derived(
		followingId ? (members.find((m) => m.id === followingId) ?? null) : null,
	);
	const showAvatars = $derived(display !== 'banner');
	const showBanner = $derived(display !== 'avatars' && Boolean(followingMember));
	const resolvedAria = $derived(
		ariaLabel ?? `${members.length} ${members.length === 1 ? 'person' : 'people'} here`,
	);

	function showSelfBadge(member: PresenceMember): boolean {
		if (!member.self) return false;
		const name = member.name.trim().toLowerCase();
		const tag = youLabel.trim().toLowerCase();
		return Boolean(tag) && name !== tag && !name.includes(`(${tag})`);
	}

	function handleFollow(id: string) {
		open = false;
		onFollow?.(id);
	}

	function handleStop() {
		open = false;
		onStopFollow?.();
	}
</script>

{#if showAvatars || showBanner}
	<div
		class={`ps-root ${className}`.trim()}
		data-display={display}
		data-open={open ? 'true' : undefined}
	>
		{#if showAvatars}
			{#if members.length === 0}
				{#if emptyLabel}
					<span class="ps-empty">
						<Icon icon={Users} size={13} />
						<span>{emptyLabel}</span>
					</span>
				{/if}
			{:else}
				<Popover bind:open align="end" ariaLabel={menuLabel}>
					{#snippet trigger()}
						<button
							type="button"
							class="ps-trigger"
							data-presence-trigger=""
							aria-label={resolvedAria}
							aria-haspopup="dialog"
							aria-expanded={open}
							onclick={() => (open = !open)}
						>
							<span class="ps-stack">
								{#each visible as member (member.id)}
									<span
										class="ps-avatar"
										data-presence-avatar=""
										data-tone={member.tone ?? 'plain'}
										title={member.name}
									>
										<span>{member.initials}</span>
										{#if member.online}
											<span class="ps-dot" aria-hidden="true"></span>
										{/if}
									</span>
								{/each}
								{#if overflow > 0}
									<span class="ps-more">+{overflow}</span>
								{/if}
							</span>
						</button>
					{/snippet}

					{#snippet content()}
						<div class="ps-menu">
							<div class="ps-menu-head">
								<span class="ps-menu-title">{menuLabel}</span>
								{#if !menuLabel.includes(String(members.length))}
									<span class="ps-menu-count">{members.length}</span>
								{/if}
							</div>
							<div class="ps-list">
								{#each members as member (member.id)}
									<div class="ps-row">
										<span class="ps-avatar" data-tone={member.tone ?? 'plain'} aria-hidden="true">
											<span>{member.initials}</span>
											{#if member.online}
												<span class="ps-dot"></span>
											{/if}
										</span>
										<div class="ps-info">
											<div class="ps-name-row">
												<span class="ps-name">{member.name}</span>
												{#if showSelfBadge(member)}
													<Badge tone="neutral">{youLabel}</Badge>
												{/if}
											</div>
											{#if member.where}
												<span class="ps-where">{member.where}</span>
											{/if}
										</div>
										{#if !member.self}
											{#if followingId === member.id}
												<button type="button" class="ps-action" onclick={handleStop}>
													{stopFollowingLabel}
												</button>
											{:else if onFollow}
												<button type="button" class="ps-action" onclick={() => handleFollow(member.id)}>
													{followLabel}
												</button>
											{/if}
										{/if}
									</div>
								{/each}
							</div>
						</div>
					{/snippet}
				</Popover>
			{/if}
		{/if}

		{#if showBanner && followingMember}
			<div class="ps-follow-wrap">
				<div
					class="ps-follow"
					role="status"
					data-tone={followingMember.tone ?? 'teal'}
				>
					<span class="ps-follow-copy">
						<span class="ps-follow-ic" aria-hidden="true">
							<Icon icon={Eye} size={14} />
						</span>
						<span class="ps-follow-text">
							{followingLabel} {followingMember.name}{#if followingMember.where} · {followingMember.where}{/if}
						</span>
					</span>
					<button
						type="button"
						class="ps-stop"
						data-follow-stop=""
						onclick={handleStop}
					>
						{stopFollowingLabel}
					</button>
				</div>
			</div>
		{/if}
	</div>
{/if}

<style>
	.ps-root {
		position: relative;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		width: 100%;
		min-width: 0;
		max-width: 100%;
		container-type: inline-size;
	}

	.ps-root[data-open='true'] {
		z-index: 30;
	}

	.ps-root[data-display='avatars'] {
		display: inline-flex;
		width: auto;
		container-type: normal;
	}

	.ps-empty {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 4px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-3);
		font-size: var(--nv-text-meta);
		font-weight: 500;
	}

	.ps-trigger {
		display: inline-flex;
		align-items: center;
		min-height: 32px;
		padding: 0 4px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-trigger:not(:disabled):active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.ps-trigger:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
		}
	}

	.ps-stack {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.ps-avatar {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		letter-spacing: -0.04em;
		font-variant-numeric: tabular-nums;
	}

	.ps-avatar[data-tone='teal'] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ps-avatar[data-tone='orange'] {
		border-color: color-mix(in oklab, var(--nv-warn) 45%, transparent);
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.ps-avatar[data-tone='violet'] {
		border-color: color-mix(in oklab, var(--nv-violet) 45%, transparent);
		background: var(--nv-violet-soft);
		color: var(--nv-violet);
	}

	.ps-avatar[data-tone='blue'] {
		border-color: color-mix(in oklab, var(--nv-info) 45%, transparent);
		background: var(--nv-info-soft);
		color: var(--nv-info);
	}

	.ps-dot {
		position: absolute;
		right: 0;
		bottom: 0;
		width: 7px;
		height: 7px;
		border-radius: var(--nv-r-pill);
		border: 1.5px solid var(--nv-surface);
		background: var(--nv-accent);
	}

	.ps-more {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 28px;
		height: 28px;
		padding-inline: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.ps-menu {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 260px;
		max-width: 100%;
		padding: 4px;
	}

	.ps-menu-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 4px 8px;
	}

	.ps-menu-title {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
	}

	.ps-menu-count {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.ps-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ps-row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 44px;
		padding: 8px;
		border-radius: var(--nv-r-sm);
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ps-row:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ps-info {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 0;
	}

	.ps-name-row {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ps-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ps-where {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ps-action {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		height: 30px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		box-shadow: var(--nv-specular);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-action:not(:disabled):active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.ps-action:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
		}
	}

	.ps-follow-wrap {
		width: 100%;
		min-width: 0;
		container-type: inline-size;
	}

	.ps-follow {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		width: 100%;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid color-mix(in oklab, var(--nv-accent) 35%, var(--nv-border));
		background: var(--nv-accent-soft);
		color: var(--nv-text);
	}

	.ps-follow[data-tone='orange'] {
		border-color: color-mix(in oklab, var(--nv-warn) 35%, var(--nv-border));
		background: var(--nv-warn-soft);
	}

	.ps-follow[data-tone='violet'] {
		border-color: color-mix(in oklab, var(--nv-violet) 35%, var(--nv-border));
		background: var(--nv-violet-soft);
	}

	.ps-follow[data-tone='blue'] {
		border-color: color-mix(in oklab, var(--nv-info) 35%, var(--nv-border));
		background: var(--nv-info-soft);
	}

	.ps-follow-copy {
		display: flex;
		flex: 1;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.ps-follow-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	.ps-follow[data-tone='orange'] .ps-follow-ic {
		color: var(--nv-warn);
	}

	.ps-follow[data-tone='violet'] .ps-follow-ic {
		color: var(--nv-violet);
	}

	.ps-follow[data-tone='blue'] .ps-follow-ic {
		color: var(--nv-info);
	}

	.ps-follow-text {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-control);
		font-weight: 500;
	}

	.ps-stop {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		min-height: 30px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ps-stop:not(:disabled):active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.ps-stop:hover {
			background: var(--nv-surface-hover);
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.ps-trigger {
			min-height: 44px;
			padding: 4px 8px;
		}

		.ps-menu {
			min-width: 0;
			width: 100%;
		}

		.ps-row {
			min-height: 50px;
		}

		.ps-action {
			height: auto;
			min-height: 44px;
			padding: 0 16px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.ps-follow {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
			padding: 12px;
		}

		.ps-follow-text {
			white-space: normal;
			overflow-wrap: anywhere;
		}

		.ps-stop {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}

	@container (max-width: 440px) {
		.ps-trigger {
			min-height: 44px;
			padding: 4px 8px;
		}
	}

	@container (max-width: 300px) {
		.ps-follow {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
			padding: 12px;
		}

		.ps-follow-text {
			white-space: normal;
			overflow-wrap: anywhere;
		}

		.ps-stop {
			width: 100%;
		}
	}
</style>
