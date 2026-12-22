<script lang="ts">
	import { ArrowUp, ChevronsUpDown, Folder, House, MessageSquare } from '@lucide/svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Card from '../primitives/Card.svelte';
	import Skeleton from '../primitives/Skeleton.svelte';
	import StarterChips, { type StarterChipItem } from './StarterChips.svelte';

	type Area = 'profile' | 'workspace' | 'starters';

	type Props = {
		workspace: string;
		name: string;
		role: string;
		greeting: string;
		composer: string;
		starters: StarterChipItem[];
		nav: [string, string, string];
		highlight?: Area | null;
		class?: string;
	};

	let { workspace, name, role, greeting, composer, starters, nav, highlight = null, class: className = '' }: Props = $props();

	const initial = (text: string) => text.trim().charAt(0).toUpperCase();
	const icons = [House, MessageSquare, Folder];
</script>

<div class={`nv-wp ${className}`.trim()} inert>
	<div class="nv-wp-rail">
		<div class="nv-wp-area nv-wp-ws" data-highlight={highlight === 'workspace'}>
			<span class="nv-wp-badge">{initial(workspace)}</span>
			{#if workspace.trim()}
				<span class="nv-wp-ws-name">{workspace}</span>
			{:else}
				<Skeleton width="72px" height="10px" />
			{/if}
			<Icon icon={ChevronsUpDown} size={13} />
		</div>

		<ul class="nv-wp-nav">
			{#each nav as label, index (label)}
				<li class="nv-wp-nav-item" data-active={index === 0}>
					<Icon icon={icons[index]} size={14} />
					<span>{label}</span>
				</li>
			{/each}
		</ul>

		<div class="nv-wp-area nv-wp-user" data-highlight={highlight === 'profile'}>
			<span class="nv-wp-avatar">{initial(name)}</span>
			<span class="nv-wp-who">
				{#if name.trim()}
					<span class="nv-wp-name">{name}</span>
				{:else}
					<Skeleton width="64px" height="10px" />
				{/if}
				{#if role.trim()}
					<span class="nv-wp-role">{role}</span>
				{:else}
					<Skeleton width="88px" height="8px" />
				{/if}
			</span>
		</div>
	</div>

	<Card elevation="panel" padding="none">
		<div class="nv-wp-home">
			<Mascot agent="nomi" size={32} live={false} />
			<p class="nv-wp-greeting">{greeting}</p>
			<div class="nv-wp-composer" data-nv-composer>
				<div class="nv-wp-composer-inner" data-nv-composer-inner>
					<span class="nv-wp-placeholder">{composer}</span>
					<span class="nv-wp-send"><Icon icon={ArrowUp} size={13} /></span>
				</div>
			</div>
			<div class="nv-wp-area nv-wp-starters" data-highlight={highlight === 'starters'}>
				<StarterChips items={starters} />
			</div>
		</div>
	</Card>
</div>

<style>
	.nv-wp {
		display: grid;
		grid-template-columns: 148px minmax(0, 1fr);
		width: 100%;
		max-width: 560px;
		min-height: 400px;
		padding: var(--nv-shell-inset);
		padding-inline-start: 0;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-xl);
		background: var(--nv-rail);
		box-shadow: var(--nv-shadow-float);
		color: var(--nv-text);
		font-size: 12.5px;
	}

	.nv-wp-rail {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 12px;
		padding: 4px 8px;
	}

	.nv-wp-area {
		border-radius: var(--nv-r-md);
		outline: 1.5px dashed transparent;
		outline-offset: 2px;
		transition: outline-color var(--nv-dur-base) ease;
	}

	.nv-wp-area[data-highlight='true'] {
		outline-color: var(--nv-accent);
	}

	.nv-wp-ws {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
		padding: 6px;
		color: var(--nv-text-3);
	}

	.nv-wp-badge {
		display: grid;
		width: 22px;
		height: 22px;
		flex-shrink: 0;
		place-items: center;
		border-radius: var(--nv-r-xs);
		background: var(--nv-accent);
		color: var(--nv-bg);
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.nv-wp-ws-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nv-wp-nav {
		display: grid;
		gap: 2px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.nv-wp-nav-item {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
		padding: 6px 8px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
	}

	.nv-wp-nav-item[data-active='true'] {
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 500;
	}

	.nv-wp-user {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
		margin-block-start: auto;
		padding: 6px;
	}

	.nv-wp-avatar {
		display: grid;
		width: 26px;
		height: 26px;
		flex-shrink: 0;
		place-items: center;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.nv-wp-who {
		display: grid;
		min-width: 0;
		gap: 4px;
	}

	.nv-wp-name {
		overflow: hidden;
		font-weight: var(--nv-weight-medium, 500);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nv-wp-role {
		overflow: hidden;
		color: var(--nv-text-3);
		font-size: 11px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nv-wp-home {
		display: flex;
		height: 100%;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 14px;
		padding: 24px 16px;
		text-align: center;
	}

	.nv-wp-greeting {
		margin: 0;
		font-size: 18px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		letter-spacing: -0.02em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.nv-wp-composer {
		width: 100%;
	}

	.nv-wp-composer-inner {
		display: flex;
		min-height: 64px;
		align-items: flex-end;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 12px;
		text-align: start;
	}

	.nv-wp-placeholder {
		align-self: flex-start;
		min-width: 0;
		color: var(--nv-text-3);
	}

	.nv-wp-send {
		display: grid;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		place-items: center;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-bg);
	}

	.nv-wp-starters {
		width: 100%;
	}

	@media (prefers-reduced-motion: reduce) {
		.nv-wp-area {
			transition: none;
		}
	}
</style>
