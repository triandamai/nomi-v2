<script lang="ts">
	import { HelpCircle } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';

	type Props = {
		title: string;
		roleTag?: string;
		preview?: string;
		updated: string;
		agent: CrewId;
		members?: CrewId[];
		unread?: number;
		needsYou?: boolean;
		working?: boolean;
		active?: boolean;
		needsLabel?: string;
		unreadLabel?: string;
		workingLabel?: string;
		onclick?: () => void;
	};

	let {
		title,
		roleTag = '',
		preview = '',
		updated,
		agent,
		members,
		unread = 0,
		needsYou = false,
		working = false,
		active = false,
		needsLabel = 'Needs decision',
		unreadLabel,
		workingLabel = 'Working',
		onclick,
	}: Props = $props();
</script>

<button
	type="button"
	class="cr-row"
	data-active={active}
	data-needs={needsYou ? 'true' : undefined}
	data-working={working ? 'true' : undefined}
	{onclick}
>
	<span class="cr-mascot">
		{#if members?.length}
			<span class="cr-cluster" aria-hidden="true">
				{#each members.slice(0, 4) as memberId (memberId)}
					<Mascot agent={memberId} size={16} live={false} />
				{/each}
			</span>
		{:else}
			<Mascot {agent} size={32} live={false} />
		{/if}
		{#if needsYou}
			<span class="cr-needs-dot" aria-label={needsLabel}>
				<Icon icon={HelpCircle} size={12} />
			</span>
		{:else if working}
			<span class="cr-working-dot" aria-label={workingLabel}></span>
		{:else if unread > 0}
			<span class="cr-unread-dot" aria-label={unreadLabel ?? `${unread} unread`}>{unread}</span>
		{/if}
	</span>

	<span class="cr-body">
		<span class="cr-top">
			<span class="cr-name">{title}</span>
			{#if roleTag}
				<span class="cr-role">{roleTag}</span>
			{/if}
			<span class="cr-time">{updated}</span>
		</span>
		{#if preview}
			<span class="cr-preview">{preview}</span>
		{/if}
	</span>
</button>

<style>
	.cr-row {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 10px;
		padding: 8px 10px;
		border-radius: 11px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background 120ms ease;
	}

	@media (hover: hover) {
		.cr-row:hover {
			background: var(--nv-surface-hover);
		}
	}

	.cr-row[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		box-shadow: var(--nv-specular);
	}

	.cr-mascot {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
	}

	.cr-cluster {
		display: grid;
		grid-template-columns: repeat(2, 16px);
		gap: 2px;
	}

	.cr-needs-dot,
	.cr-unread-dot {
		position: absolute;
		right: -2px;
		bottom: -2px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 16px;
		height: 16px;
		padding: 0 4px;
		border-radius: 999px;
		border: 2px solid var(--nv-rail);
		font-size: 9.5px;
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.cr-needs-dot {
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
	}

	.cr-unread-dot {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.cr-working-dot {
		position: absolute;
		right: 0;
		bottom: 0;
		width: 11px;
		height: 11px;
		border-radius: 999px;
		border: 2px solid var(--nv-rail);
		background: var(--nv-accent);
	}

	.cr-body {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.cr-top {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.cr-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.cr-role {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 10px;
		font-weight: 500;
		flex-shrink: 0;
	}

	.cr-time {
		margin-inline-start: auto;
		font-size: 11px;
		color: var(--nv-text-3);
		flex-shrink: 0;
		font-variant-numeric: tabular-nums;
	}

	.cr-preview {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-3);
	}
</style>
