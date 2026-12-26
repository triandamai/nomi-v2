<script lang="ts">
	import { House, Inbox, Layers, MessageSquare, Settings } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type MobileTabId = 'home' | 'crew' | 'apps' | 'inbox' | 'settings';

	type Props = {
		active: MobileTabId;
		crewBadge?: number;
		inboxBadge?: number;
		ariaLabel?: string;
		labels?: Partial<Record<MobileTabId, string>>;
		hrefs?: Partial<Record<MobileTabId, string>>;
		onselect?: (tab: MobileTabId) => void;
	};

	let {
		active = $bindable(),
		crewBadge = 0,
		inboxBadge = 0,
		ariaLabel = 'Mobile navigation',
		labels = {},
		hrefs,
		onselect,
	}: Props = $props();

	const ITEMS: { id: MobileTabId; label: string; icon: typeof House }[] = [
		{ id: 'home', label: 'Home', icon: House },
		{ id: 'crew', label: 'Crew', icon: MessageSquare },
		{ id: 'apps', label: 'Apps', icon: Layers },
		{ id: 'inbox', label: 'Inbox', icon: Inbox },
		{ id: 'settings', label: 'Settings', icon: Settings },
	];
</script>

<nav class="mtb-nav" aria-label={ariaLabel}>
	{#each ITEMS as item (item.id)}
		{@const count = item.id === 'crew' ? crewBadge : item.id === 'inbox' ? inboxBadge : 0}
		{@const href = hrefs?.[item.id]}
		{#if href}
			<a
				{href}
				class="mtb-tab"
				data-active={active === item.id}
				aria-current={active === item.id ? 'page' : undefined}
				onclick={() => {
					active = item.id;
					onselect?.(item.id);
				}}
			>
				<span class="mtb-icon">
					<Icon icon={item.icon} size={18} />
					{#if count > 0}
						<span class="mtb-badge" aria-label={`${count} unread`}>{count}</span>
					{/if}
				</span>
				<span>{labels[item.id] ?? item.label}</span>
			</a>
		{:else}
			<button
				type="button"
				class="mtb-tab"
				data-active={active === item.id}
				aria-current={active === item.id ? 'page' : undefined}
				onclick={() => {
					active = item.id;
					onselect?.(item.id);
				}}
			>
				<span class="mtb-icon">
					<Icon icon={item.icon} size={18} />
					{#if count > 0}
						<span class="mtb-badge" aria-label={`${count} unread`}>{count}</span>
					{/if}
				</span>
				<span>{labels[item.id] ?? item.label}</span>
			</button>
		{/if}
	{/each}
</nav>

<style>
	.mtb-nav {
		display: grid;
		width: 100%;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		padding: 6px 6px max(8px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-rail) 94%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
	}

	.mtb-tab {
		display: flex;
		min-width: 0;
		min-height: 48px;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 3px;
		border: 0;
		border-radius: 10px;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 11px;
		font-weight: 500;
		white-space: nowrap;
		text-decoration: none;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mtb-tab:active {
		transform: scale(0.96);
	}

	.mtb-tab[data-active='true'] {
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	@media (hover: hover) and (pointer: fine) {
		.mtb-tab:hover:not([data-active='true']) {
			color: var(--nv-text);
		}
	}

	.mtb-icon {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.mtb-badge {
		position: absolute;
		top: -5px;
		right: -9px;
		min-width: 15px;
		height: 15px;
		padding: 0 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 9.5px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 15px;
		text-align: center;
		font-variant-numeric: tabular-nums;
	}
</style>
