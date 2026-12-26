<script lang="ts">
	import type { Snippet } from 'svelte';
	import {
		Bell,
		Bot,
		Brain,
		Cpu,
		CreditCard,
		FileText,
		FolderKanban,
		Link2,
		SlidersHorizontal,
		User,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type SettingsSectionId =
		| 'general'
		| 'profile'
		| 'workspaces'
		| 'crew'
		| 'models'
		| 'connections'
		| 'memory'
		| 'notifications'
		| 'plan'
		| 'legal';

	export const SETTINGS_SECTIONS: { id: SettingsSectionId; label: string; icon: typeof User }[] = [
		{ id: 'general', label: 'General', icon: SlidersHorizontal },
		{ id: 'profile', label: 'Profile', icon: User },
		{ id: 'workspaces', label: 'Workspaces', icon: FolderKanban },
		{ id: 'crew', label: 'Crew', icon: Bot },
		{ id: 'models', label: 'Models & Keys', icon: Cpu },
		{ id: 'connections', label: 'Connections', icon: Link2 },
		{ id: 'memory', label: 'Memory', icon: Brain },
		{ id: 'notifications', label: 'Notifications', icon: Bell },
		{ id: 'plan', label: 'Plan & Usage', icon: CreditCard },
		{ id: 'legal', label: 'Legal & Export', icon: FileText },
	];

	type Props = {
		active?: SettingsSectionId;
		children: Snippet;
	};

	let { active = $bindable<SettingsSectionId>('general'), children }: Props = $props();
</script>

<div class="ss-wrap">
	<div class="ss-shell">
		<nav class="ss-nav" aria-label="Settings sections">
			{#each SETTINGS_SECTIONS as sec (sec.id)}
				<button
					type="button"
					class="ss-item"
					data-active={active === sec.id}
					aria-current={active === sec.id ? 'page' : undefined}
					onclick={() => (active = sec.id)}
				>
					<Icon icon={sec.icon} size={14} />
					<span>{sec.label}</span>
				</button>
			{/each}
		</nav>

		<div class="ss-content">
			{@render children()}
		</div>
	</div>
</div>

<style>
	.ss-wrap {
		width: 100%;
		container-type: inline-size;
	}

	.ss-shell {
		display: grid;
		width: 100%;
		grid-template-columns: 204px minmax(0, 1fr);
		gap: 20px;
		align-items: start;
	}

	.ss-nav {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.ss-item {
		display: flex;
		min-height: 34px;
		align-items: center;
		gap: 8px;
		padding: 0 10px;
		border-radius: 9px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		text-align: start;
		white-space: nowrap;
		cursor: pointer;
	}

	@media (hover: hover) {
		.ss-item:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ss-item[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		box-shadow: var(--nv-specular);
	}

	.ss-content {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 14px;
	}

	@container (max-width: 640px) {
		.ss-shell {
			grid-template-columns: minmax(0, 1fr);
			gap: 14px;
		}

		.ss-nav {
			flex-direction: row;
			overflow-x: auto;
			padding-bottom: 4px;
			gap: 6px;
			scrollbar-width: none;
		}

		.ss-item {
			flex-shrink: 0;
			min-height: 36px;
			border-color: var(--nv-border);
			background: var(--nv-surface);
		}
	}

	@media (max-width: 768px) {
		.ss-shell {
			grid-template-columns: minmax(0, 1fr);
			gap: 14px;
		}

		.ss-nav {
			flex-direction: row;
			overflow-x: auto;
			padding-bottom: 4px;
			gap: 6px;
			scrollbar-width: none;
		}

		.ss-item {
			flex-shrink: 0;
			min-height: 36px;
			border-color: var(--nv-border);
			background: var(--nv-surface);
		}
	}
</style>
