<script lang="ts">
	import {
		ChevronDown,
		ChevronLeft,
		Code2,
		Download,
		Eye,
		LayoutGrid,
		Monitor,
		Palette,
		Rocket,
		Share2,
		Smartphone,
		SquareTerminal,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';

	type ViewTab = 'preview' | 'code' | 'design';
	type Device = 'desktop' | 'phone';
	type MobilePane = 'chat' | 'stage';

	type Props = {
		appName?: string;
		version?: string;
		unpublishedChanges?: number;
		activeTab?: ViewTab;
		device?: Device;
		mobilePane?: MobilePane;
		onPublish?: () => void;
		onTools?: () => void;
	};

	let {
		appName = 'Warung Kopi Menu',
		version = 'v3',
		unpublishedChanges = 2,
		activeTab = $bindable<ViewTab>('preview'),
		device = $bindable<Device>('desktop'),
		mobilePane = $bindable<MobilePane>('stage'),
		onPublish,
		onTools,
	}: Props = $props();
</script>

<div class="pb-shell">
	<div class="pb-desk">
		<div class="pb-left">
			<div class="pb-tabs" role="tablist" aria-label="Workspace view">
				<button type="button" role="tab" aria-selected={activeTab === 'preview'} class="pb-tab" onclick={() => (activeTab = 'preview')}>
					<Icon icon={Eye} size={13} />
					<span>Preview</span>
				</button>
				<button type="button" role="tab" aria-selected={activeTab === 'code'} class="pb-tab" onclick={() => (activeTab = 'code')}>
					<Icon icon={Code2} size={13} />
					<span>Code</span>
				</button>
				<button type="button" role="tab" aria-selected={activeTab === 'design'} class="pb-tab" onclick={() => (activeTab = 'design')}>
					<Icon icon={Palette} size={13} />
					<span>Design</span>
				</button>
			</div>

			<div class="pb-device">
				<button type="button" class="pb-dev-btn" data-active={device === 'desktop'} aria-label="Desktop preview" onclick={() => (device = 'desktop')}>
					<Icon icon={Monitor} size={14} />
				</button>
				<button type="button" class="pb-dev-btn" data-active={device === 'phone'} aria-label="Mobile preview" onclick={() => (device = 'phone')}>
					<Icon icon={Smartphone} size={14} />
				</button>
			</div>
		</div>

		<div class="pb-right">
			<button type="button" class="pb-ver">
				<span>{version}</span>
				<Icon icon={ChevronDown} size={12} />
			</button>
			<button type="button" class="pb-icon" aria-label="Share URL">
				<Icon icon={Share2} size={14} />
			</button>
			<button type="button" class="pb-icon" aria-label="Export repo">
				<Icon icon={Download} size={14} />
			</button>
			<button type="button" class="pb-publish" onclick={() => onPublish?.()}>
				<Icon icon={Rocket} size={13} />
				<span>Publish</span>
				{#if unpublishedChanges > 0}
					<span class="pb-count">{unpublishedChanges}</span>
				{/if}
			</button>
		</div>
	</div>

	<div class="pb-mobile">
		<div class="pb-m-top">
			<div class="pb-m-id">
				<button type="button" class="pb-m-back" aria-label="Back to apps">
					<Icon icon={ChevronLeft} size={18} />
				</button>
				<Mascot agent="koda" size={20} live={false} />
				<span class="pb-m-name">{appName}</span>
			</div>
			<div class="pb-m-actions">
				<button type="button" class="pb-icon" aria-label="Workspace tools" onclick={() => onTools?.()}>
					<Icon icon={LayoutGrid} size={14} />
				</button>
				<button type="button" class="pb-publish" onclick={() => onPublish?.()}>
					<Icon icon={Rocket} size={13} />
					<span>Publish</span>
					{#if unpublishedChanges > 0}
						<span class="pb-count">{unpublishedChanges}</span>
					{/if}
				</button>
			</div>
		</div>
		<div class="pb-m-seg-row">
			<div class="pb-m-seg" role="tablist" aria-label="Build pane">
				<button type="button" role="tab" aria-selected={mobilePane === 'chat'} class="pb-m-seg-btn" onclick={() => (mobilePane = 'chat')}>
					Chat
				</button>
				<button type="button" role="tab" aria-selected={mobilePane === 'stage'} class="pb-m-seg-btn" onclick={() => (mobilePane = 'stage')}>
					Preview
				</button>
			</div>
			<button type="button" class="pb-m-console" aria-label="Toggle console">
				<Icon icon={SquareTerminal} size={14} />
				<span class="pb-m-dot" aria-hidden="true"></span>
			</button>
		</div>
	</div>
</div>

<style>
	.pb-shell {
		width: 100%;
		container-type: inline-size;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		overflow: hidden;
	}

	.pb-desk {
		display: flex;
		height: var(--nv-topbar-h);
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding-inline: 12px;
	}

	.pb-mobile {
		display: none;
	}

	.pb-left,
	.pb-right {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.pb-tabs,
	.pb-device {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 3px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.pb-tab {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 26px;
		padding: 0 9px;
		border-radius: 6px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.pb-tab[aria-selected='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
	}

	.pb-dev-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		border-radius: 6px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.pb-dev-btn[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.pb-ver,
	.pb-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		height: 30px;
		padding: 0 9px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.pb-icon {
		width: 30px;
		padding: 0;
	}

	.pb-publish {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding: 0 11px;
		border-radius: 8px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
	}

	.pb-count {
		padding: 0 5px;
		border-radius: 999px;
		background: oklch(0 0 0 / 0.18);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	@container (max-width: 560px) {
		.pb-desk {
			display: none;
		}

		.pb-mobile {
			display: flex;
			flex-direction: column;
			gap: 8px;
			padding: 8px 10px 10px;
		}

		.pb-m-top {
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 8px;
		}

		.pb-m-id,
		.pb-m-actions {
			display: flex;
			min-width: 0;
			align-items: center;
			gap: 6px;
		}

		.pb-m-back {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 32px;
			height: 32px;
			border-radius: 8px;
			border: 0;
			background: transparent;
			color: var(--nv-text-2);
			cursor: pointer;
		}

		.pb-m-name {
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
			font-size: 13.5px;
			font-weight: 600;
		}

		.pb-m-seg-row {
			display: flex;
			align-items: center;
			gap: 8px;
		}

		.pb-m-seg {
			display: grid;
			flex: 1;
			grid-template-columns: 1fr 1fr;
			gap: 3px;
			padding: 3px;
			border-radius: 10px;
			border: 1px solid var(--nv-border);
			background: var(--nv-rail);
		}

		.pb-m-seg-btn {
			height: 30px;
			border-radius: 7px;
			border: 1px solid transparent;
			background: transparent;
			color: var(--nv-text-3);
			font-size: 12.5px;
			font-weight: 500;
			cursor: pointer;
		}

		.pb-m-seg-btn[aria-selected='true'] {
			border-color: var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text);
			font-weight: 600;
		}

		.pb-m-console {
			position: relative;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			width: 36px;
			height: 36px;
			border-radius: 9px;
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text-2);
			cursor: pointer;
		}

		.pb-m-dot {
			position: absolute;
			top: 6px;
			right: 6px;
			width: 6px;
			height: 6px;
			border-radius: 999px;
			background: var(--nv-accent);
		}
	}
</style>
