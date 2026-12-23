<script lang="ts">
	import type { Snippet } from 'svelte';
	import {
		CalendarClock,
		House,
		Inbox,
		Layers,
		MessageSquare,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';

	export type AppSpineActive = 'home' | 'chats' | 'schedule' | 'projects' | 'inbox' | 'settings' | 'none';

	export type AppSpineProps = {
		active: AppSpineActive;
		streaming?: boolean;
		unread?: number;
		labels?: {
			appName?: string;
			home?: string;
			chats?: string;
			schedule?: string;
			projects?: string;
			inbox?: string;
		};
		current?: string;
		onCurrent?: () => void;
		profile?: Snippet;
	};

	let {
		active,
		streaming = false,
		unread = 0,
		labels = {},
		current,
		onCurrent,
		profile,
	}: AppSpineProps = $props();

	const appNameLabel = $derived(labels.appName ?? 'Nomi');
	const homeLabel = $derived(labels.home ?? 'Home');
	const chatsLabel = $derived(labels.chats ?? 'Crew');
	const scheduleLabel = $derived(labels.schedule ?? 'Schedule');
	const projectsLabel = $derived(labels.projects ?? 'Apps');
	const inboxLabel = $derived(labels.inbox ?? 'Inbox');

	function press(event: MouseEvent & { currentTarget: HTMLAnchorElement }) {
		if (!onCurrent || event.currentTarget.getAttribute('href') !== current || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
		event.preventDefault();
		onCurrent();
	}
</script>

<div class="nv-spine-group" data-app-spine="top">
	<a href="/" class="nv-spine-brand" aria-label={appNameLabel} title={appNameLabel}>
		{#if streaming}
			<span class="nv-spine-halo" aria-hidden="true"></span>
		{/if}
		<Mascot agent="nomi" size={32} live mood={streaming ? 'thinking' : 'idle'} />
	</a>
	<a
		href="/"
		class="nv-spine-btn"
		onclick={press}
		data-active={active === 'home'}
		aria-label={homeLabel}
		title={homeLabel}
		aria-current={active === 'home' ? 'page' : undefined}
	>
		<Icon icon={House} size={16} />
	</a>
	<a
		href="/chats"
		class="nv-spine-btn"
		onclick={press}
		data-active={active === 'chats'}
		aria-label={chatsLabel}
		title={chatsLabel}
		aria-current={active === 'chats' ? 'page' : undefined}
	>
		<Icon icon={MessageSquare} size={16} />
	</a>
	<a
		href="/schedule"
		class="nv-spine-btn"
		onclick={press}
		data-active={active === 'schedule'}
		aria-label={scheduleLabel}
		title={scheduleLabel}
		aria-current={active === 'schedule' ? 'page' : undefined}
	>
		<Icon icon={CalendarClock} size={16} />
	</a>
	<a
		href="/projects"
		class="nv-spine-btn"
		onclick={press}
		data-active={active === 'projects'}
		aria-label={projectsLabel}
		title={projectsLabel}
		aria-current={active === 'projects' ? 'page' : undefined}
	>
		<Icon icon={Layers} size={16} />
	</a>
	<a
		href="/inbox"
		class="nv-spine-btn"
		onclick={press}
		data-active={active === 'inbox'}
		aria-label={inboxLabel}
		title={inboxLabel}
		aria-current={active === 'inbox' ? 'page' : undefined}
	>
		<Icon icon={Inbox} size={16} />
		{#if unread > 0}
			<span class="nv-spine-badge" aria-label={`${unread} need you`}>{unread}</span>
		{/if}
	</a>
</div>

<div class="nv-spine-group" data-app-spine="bottom">
	{@render profile?.()}
</div>

<style>
	.nv-spine-group {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
	}

	.nv-spine-brand {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border-radius: var(--nv-r-sm);
		margin-bottom: 8px;
		text-decoration: none;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.nv-spine-brand:active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.nv-spine-brand:hover {
			transform: scale(1.04);
		}
	}

	.nv-spine-halo {
		position: absolute;
		inset: -6px;
		border-radius: var(--nv-r-pill);
		background: conic-gradient(
			from 0deg in oklab,
			var(--nv-aura-1),
			var(--nv-aura-2),
			var(--nv-aura-4),
			var(--nv-aura-5),
			var(--nv-aura-3)
		);
		filter: blur(11px);
		opacity: 0.9;
		pointer-events: none;
	}

	.nv-spine-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		text-decoration: none;
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.nv-spine-btn[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.nv-spine-btn:active {
		transform: scale(0.95);
	}

	@media (hover: hover) and (pointer: fine) {
		.nv-spine-btn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.nv-spine-badge {
		position: absolute;
		top: 2px;
		right: 2px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 16px;
		height: 16px;
		padding: 0 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1;
		font-variant-numeric: tabular-nums;
	}
</style>
