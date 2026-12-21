<script lang="ts">
	import type { Snippet } from 'svelte';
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
	import Badge from '../primitives/Badge.svelte';
	import Popover from '../primitives/Popover.svelte';

	export type PreviewViewTab = 'preview' | 'code' | 'design';
	export type PreviewDevice = 'desktop' | 'phone';
	export type PreviewMobilePane = 'chat' | 'stage';

	export type PreviewVersion = {
		id: string;
		label: string;
		summary?: string;
		time?: string;
		current?: boolean;
	};

	const DEFAULT_TABS: readonly PreviewViewTab[] = ['preview', 'code', 'design'];

	type Props = {
		appName?: string;
		version?: string;
		versions?: PreviewVersion[];
		unpublishedChanges?: number;
		activeTab?: PreviewViewTab | null;
		tabs?: readonly PreviewViewTab[];
		tabRole?: 'tab' | 'radio';
		tabsAriaLabel?: string;
		tabLabels?: Partial<Record<PreviewViewTab, string>>;
		surface?: 'card' | 'flush';
		device?: PreviewDevice;
		showDeviceToggle?: boolean;
		showVersion?: boolean;
		showShare?: boolean;
		showExport?: boolean;
		shareLabel?: string;
		exportLabel?: string;
		mobilePane?: PreviewMobilePane;
		stageLabel?: string;
		backHref?: string;
		backLabel?: string;
		consoleOpen?: boolean;
		consoleErrors?: number;
		publishing?: boolean;
		publishDisabled?: boolean;
		trailLead?: Snippet;
		presence?: Snippet;
		publishAction?: Snippet;
		banner?: Snippet;
		onBack?: () => void;
		onTabChange?: (tab: PreviewViewTab) => void;
		onDeviceChange?: (device: PreviewDevice) => void;
		onVersion?: (versionId: string) => void;
		onShare?: () => void;
		onExport?: () => void;
		onToggleConsole?: () => void;
		onPublish?: () => void;
		onTools?: () => void;
		class?: string;
	};

	let {
		appName = 'Warung Kopi Menu',
		version = 'v3',
		versions,
		unpublishedChanges = 2,
		activeTab = $bindable<PreviewViewTab | null>('preview'),
		tabs = DEFAULT_TABS,
		tabRole = 'tab',
		tabsAriaLabel = 'Workspace view',
		tabLabels,
		surface = 'card',
		device = $bindable<PreviewDevice>('desktop'),
		showDeviceToggle = true,
		showVersion = true,
		showShare = true,
		showExport = true,
		shareLabel = 'Share URL',
		exportLabel = 'Export repo',
		mobilePane = $bindable<PreviewMobilePane>('stage'),
		stageLabel,
		backHref,
		backLabel = 'Back to apps',
		consoleOpen = false,
		consoleErrors = 0,
		publishing = false,
		publishDisabled = false,
		trailLead,
		presence,
		publishAction,
		banner,
		onBack,
		onTabChange,
		onDeviceChange,
		onVersion,
		onShare,
		onExport,
		onToggleConsole,
		onPublish,
		onTools,
		class: className = '',
	}: Props = $props();

	let versionsOpen = $state(false);

	const previewTabLabel = $derived(tabLabels?.preview ?? 'Preview');
	const codeTabLabel = $derived(tabLabels?.code ?? 'Code');
	const designTabLabel = $derived(tabLabels?.design ?? 'Design');

	const computedStageLabel = $derived(
		stageLabel ?? (activeTab === 'code' ? codeTabLabel : activeTab === 'design' ? designTabLabel : previewTabLabel),
	);
	const isPublishDisabled = $derived(publishDisabled || publishing);
	const publishText = $derived(publishing ? 'Publishing…' : 'Publish');

	function selectTab(next: PreviewViewTab) {
		activeTab = next;
		onTabChange?.(next);
	}

	function selectDevice(next: PreviewDevice) {
		device = next;
		onDeviceChange?.(next);
	}

	function selectVersion(id: string) {
		versionsOpen = false;
		onVersion?.(id);
	}

	function handleTabsKeydown(event: KeyboardEvent) {
		if (tabs.length < 2 || !activeTab) return;
		const idx = tabs.indexOf(activeTab);
		if (idx < 0) return;
		let nextIdx = -1;
		if (event.key === 'ArrowRight' || event.key === 'ArrowDown') nextIdx = (idx + 1) % tabs.length;
		else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') nextIdx = (idx - 1 + tabs.length) % tabs.length;
		else if (event.key === 'Home') nextIdx = 0;
		else if (event.key === 'End') nextIdx = tabs.length - 1;
		if (nextIdx < 0) return;
		event.preventDefault();
		const nextTab = tabs[nextIdx];
		selectTab(nextTab);
		const container = event.currentTarget as HTMLElement | null;
		const btn = container?.querySelector<HTMLButtonElement>(`[data-pb-tab="${nextTab}"]`);
		btn?.focus();
	}

	function handleMobileSegKeydown(event: KeyboardEvent) {
		if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight' && event.key !== 'Home' && event.key !== 'End') return;
		event.preventDefault();
		const next: 'chat' | 'stage' =
			event.key === 'Home' ? 'chat' : event.key === 'End' ? 'stage' : mobilePane === 'chat' ? 'stage' : 'chat';
		mobilePane = next;
		const container = event.currentTarget as HTMLElement | null;
		const btn = container?.querySelector<HTMLButtonElement>(`[data-pb-pane="${next}"]`);
		btn?.focus();
	}

	const consoleErrorSuffix = $derived(
		consoleErrors > 0 ? ` (${consoleErrors} errors)` : '',
	);
</script>

<div
	class={`pb-shell ${className}`.trim()}
	data-surface={surface}
	data-menu-open={versionsOpen ? 'true' : undefined}
>
	<div class="pb-desk">
		<div class="pb-left">
			{#if backHref}
				<a href={backHref} class="pb-icon" aria-label={backLabel}>
					<Icon icon={ChevronLeft} size={15} />
				</a>
			{:else if onBack}
				<button type="button" class="pb-icon" aria-label={backLabel} onclick={() => onBack?.()}>
					<Icon icon={ChevronLeft} size={15} />
				</button>
			{/if}

			{#if tabs.length > 0}
				<div
					class="pb-tabs"
					role={tabRole === 'radio' ? 'radiogroup' : 'tablist'}
					tabindex="-1"
					aria-label={tabsAriaLabel}
					onkeydown={handleTabsKeydown}
				>
					{#if tabs.includes('preview')}
						<button
							type="button"
							role={tabRole}
							data-pb-tab="preview"
							tabindex={activeTab === 'preview' ? 0 : -1}
							aria-selected={tabRole === 'tab' ? activeTab === 'preview' : undefined}
							aria-checked={tabRole === 'radio' ? activeTab === 'preview' : undefined}
							data-active={activeTab === 'preview' ? 'true' : undefined}
							class="pb-tab"
							onclick={() => selectTab('preview')}
						>
							<Icon icon={Eye} size={13} />
							<span>{previewTabLabel}</span>
						</button>
					{/if}
					{#if tabs.includes('code')}
						<button
							type="button"
							role={tabRole}
							data-pb-tab="code"
							tabindex={activeTab === 'code' ? 0 : -1}
							aria-selected={tabRole === 'tab' ? activeTab === 'code' : undefined}
							aria-checked={tabRole === 'radio' ? activeTab === 'code' : undefined}
							data-active={activeTab === 'code' ? 'true' : undefined}
							class="pb-tab"
							onclick={() => selectTab('code')}
						>
							<Icon icon={Code2} size={13} />
							<span>{codeTabLabel}</span>
						</button>
					{/if}
					{#if tabs.includes('design')}
						<button
							type="button"
							role={tabRole}
							data-pb-tab="design"
							tabindex={activeTab === 'design' ? 0 : -1}
							aria-selected={tabRole === 'tab' ? activeTab === 'design' : undefined}
							aria-checked={tabRole === 'radio' ? activeTab === 'design' : undefined}
							data-active={activeTab === 'design' ? 'true' : undefined}
							class="pb-tab"
							onclick={() => selectTab('design')}
						>
							<Icon icon={Palette} size={13} />
							<span>{designTabLabel}</span>
						</button>
					{/if}
				</div>
			{/if}

			{#if showDeviceToggle}
				<div class="pb-device">
					<button
						type="button"
						class="pb-dev-btn"
						data-active={device === 'desktop'}
						aria-label="Desktop preview"
						aria-pressed={device === 'desktop'}
						onclick={() => selectDevice('desktop')}
					>
						<Icon icon={Monitor} size={14} />
					</button>
					<button
						type="button"
						class="pb-dev-btn"
						data-active={device === 'phone'}
						aria-label="Mobile preview"
						aria-pressed={device === 'phone'}
						onclick={() => selectDevice('phone')}
					>
						<Icon icon={Smartphone} size={14} />
					</button>
				</div>
			{/if}
		</div>

		<div class="pb-right">
			{#if trailLead}
				<div class="pb-trail-lead">
					{@render trailLead()}
				</div>
			{/if}

			{#if presence}
				<div class="pb-presence">
					{@render presence()}
				</div>
			{/if}

			{#if showVersion}
				{#if versions && versions.length > 0}
					<Popover bind:open={versionsOpen} align="end" ariaLabel="Version history">
						{#snippet trigger()}
							<button
								type="button"
								class="pb-ver"
								aria-haspopup="dialog"
								aria-expanded={versionsOpen}
								onclick={() => (versionsOpen = !versionsOpen)}
							>
								<span>{version}</span>
								<Icon icon={ChevronDown} size={12} />
							</button>
						{/snippet}
						{#snippet content()}
							<div class="pb-ver-list">
								{#each versions as item (item.id)}
									<button
										type="button"
										class="pb-ver-item"
										data-current={item.current ? 'true' : undefined}
										onclick={() => selectVersion(item.id)}
									>
										<span class="pb-ver-code">{item.label}</span>
										<span class="pb-ver-copy">
											<span class="pb-ver-summary">{item.summary ?? item.label}</span>
											{#if item.time}
												<span class="pb-ver-time">{item.time}</span>
											{/if}
										</span>
										{#if item.current}
											<Badge tone="accent" dot>Current</Badge>
										{/if}
									</button>
								{/each}
							</div>
						{/snippet}
					</Popover>
				{:else}
					<button type="button" class="pb-ver" onclick={() => onVersion?.(version)}>
						<span>{version}</span>
						<Icon icon={ChevronDown} size={12} />
					</button>
				{/if}
			{/if}

			{#if onToggleConsole}
				<button
					type="button"
					class="pb-console-btn"
					data-pb-console=""
					data-open={consoleOpen ? 'true' : undefined}
					data-err={consoleErrors > 0 ? 'true' : undefined}
					aria-label="Toggle console"
					title={`Toggle console${consoleErrorSuffix}`}
					aria-pressed={consoleOpen}
					onclick={() => onToggleConsole?.()}
				>
					<Icon icon={SquareTerminal} size={14} />
					{#if consoleErrors > 0}
						<span class="pb-err-count">{consoleErrors}</span>
					{/if}
				</button>
			{/if}

			{#if showShare}
				<button type="button" class="pb-icon pb-share-btn" aria-label={shareLabel} onclick={() => onShare?.()}>
					<Icon icon={Share2} size={14} />
				</button>
			{/if}
			{#if showExport}
				<button type="button" class="pb-icon pb-export-btn" aria-label={exportLabel} onclick={() => onExport?.()}>
					<Icon icon={Download} size={14} />
				</button>
			{/if}
			{#if publishAction}
				{@render publishAction()}
			{:else}
				<button
					type="button"
					class="pb-publish"
					disabled={isPublishDisabled}
					aria-busy={publishing ? 'true' : undefined}
					onclick={() => onPublish?.()}
				>
					{#if publishing}
						<span class="pb-spin" aria-hidden="true"></span>
					{:else}
						<Icon icon={Rocket} size={13} />
					{/if}
					<span>{publishText}</span>
					{#if !publishing && unpublishedChanges > 0}
						<span class="pb-count">{unpublishedChanges}</span>
					{/if}
				</button>
			{/if}
		</div>
	</div>

	{#if surface !== 'flush'}
		<div class="pb-mobile">
			<div class="pb-m-top">
				<div class="pb-m-id">
					{#if backHref}
						<a href={backHref} class="pb-m-back" aria-label={backLabel}>
							<Icon icon={ChevronLeft} size={18} />
						</a>
					{:else}
						<button type="button" class="pb-m-back" aria-label={backLabel} onclick={() => onBack?.()}>
							<Icon icon={ChevronLeft} size={18} />
						</button>
					{/if}
					<Mascot agent="koda" size={20} live />
					<span class="pb-m-name">{appName}</span>
				</div>
				<div class="pb-m-actions">
					<button type="button" class="pb-m-tool" aria-label="Workspace tools" onclick={() => onTools?.()}>
						<Icon icon={LayoutGrid} size={15} />
					</button>
					{#if publishAction}
						{@render publishAction()}
					{:else}
						<button
							type="button"
							class="pb-publish"
							disabled={isPublishDisabled}
							aria-busy={publishing ? 'true' : undefined}
							onclick={() => onPublish?.()}
						>
							{#if publishing}
								<span class="pb-spin" aria-hidden="true"></span>
							{:else}
								<Icon icon={Rocket} size={13} />
							{/if}
							<span>{publishText}</span>
							{#if !publishing && unpublishedChanges > 0}
								<span class="pb-count">{unpublishedChanges}</span>
							{/if}
						</button>
					{/if}
				</div>
			</div>
			<div class="pb-m-seg-row">
				<div class="pb-m-seg" role="tablist" tabindex="-1" aria-label="Build pane" onkeydown={handleMobileSegKeydown}>
					<button
						type="button"
						role="tab"
						data-pb-pane="chat"
						tabindex={mobilePane === 'chat' ? 0 : -1}
						aria-selected={mobilePane === 'chat'}
						class="pb-m-seg-btn"
						onclick={() => (mobilePane = 'chat')}
					>
						Chat
					</button>
					<button
						type="button"
						role="tab"
						data-pb-pane="stage"
						tabindex={mobilePane === 'stage' ? 0 : -1}
						aria-selected={mobilePane === 'stage'}
						class="pb-m-seg-btn"
						onclick={() => (mobilePane = 'stage')}
					>
						{computedStageLabel}
					</button>
				</div>
				<button
					type="button"
					class="pb-m-console"
					data-open={consoleOpen ? 'true' : undefined}
					data-err={consoleErrors > 0 ? 'true' : undefined}
					aria-label="Toggle console"
					title={`Toggle console${consoleErrorSuffix}`}
					aria-pressed={consoleOpen}
					onclick={() => onToggleConsole?.()}
				>
					<Icon icon={SquareTerminal} size={15} />
					{#if consoleErrors > 0}
						<span class="pb-m-err-badge">{consoleErrors}</span>
					{:else if consoleOpen}
						<span class="pb-m-dot" aria-hidden="true"></span>
					{/if}
				</button>
			</div>
			{#if presence}
				<div class="pb-m-presence">
					{@render presence()}
				</div>
			{/if}
		</div>
	{/if}

	{#if banner}
		<div class="pb-banner">
			{@render banner()}
		</div>
	{/if}
</div>

<style>
	.pb-shell {
		position: relative;
		width: 100%;
		min-width: 0;
		container-type: inline-size;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		overflow: visible;
	}

	.pb-shell[data-menu-open='true'] {
		z-index: 30;
	}

	.pb-shell[data-surface='flush'] {
		height: 100%;
		border: 0;
		border-radius: 0;
		background: transparent;
	}

	.pb-desk {
		display: flex;
		flex-wrap: wrap;
		min-height: var(--nv-topbar-h);
		align-items: center;
		justify-content: space-between;
		gap: 8px 12px;
		padding: 8px 12px;
	}

	.pb-shell[data-surface='flush'] .pb-desk {
		height: 100%;
		min-height: 0;
		flex-wrap: nowrap;
		gap: 8px;
		padding: 0 12px;
	}

	.pb-mobile {
		display: none;
	}

	.pb-banner {
		width: 100%;
		min-width: 0;
		padding: 8px 12px;
		border-top: 1px solid var(--nv-border);
	}

	.pb-left,
	.pb-right {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-width: 0;
		max-width: 100%;
	}

	.pb-shell[data-surface='flush'] .pb-left {
		flex-wrap: nowrap;
		gap: 4px;
		flex-shrink: 0;
	}

	.pb-shell[data-surface='flush'] .pb-right {
		flex-wrap: nowrap;
		gap: 8px;
	}

	.pb-shell[data-surface='flush'] .pb-presence {
		margin-inline-end: 4px;
	}

	.pb-right {
		justify-content: flex-end;
		margin-inline-start: auto;
	}

	.pb-trail-lead {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
	}

	.pb-presence {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
		max-width: 100%;
	}

	.pb-presence :global(.ps-root) {
		width: auto;
		display: inline-flex;
		flex-wrap: nowrap;
		align-items: center;
		gap: 8px;
		container-type: normal;
	}

	.pb-presence :global(.ps-trigger) {
		border: 0;
		background: transparent;
		padding: 0;
		box-shadow: none;
	}

	.pb-presence :global(.ps-follow-wrap) {
		width: auto;
		max-width: 240px;
		container-type: normal;
	}

	.pb-presence :global(.ps-follow) {
		padding: 4px 8px;
		gap: 8px;
	}

	.pb-presence :global(.ps-stop) {
		min-height: 24px;
		padding: 0 8px;
	}

	.pb-tabs {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 4px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.pb-device {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 0;
		border: 0;
		background: transparent;
		flex-shrink: 0;
	}

	.pb-tab {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 4px;
		height: 26px;
		padding: 0 8px;
		border-radius: var(--nv-r-xs);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease;
	}

	.pb-tab::after {
		position: absolute;
		inset: -2px 0;
		content: '';
	}

	.pb-tab[aria-selected='true'],
	.pb-tab[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		box-shadow: var(--nv-specular);
	}

	.pb-dev-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.pb-dev-btn::after {
		position: absolute;
		inset: -2px;
		content: '';
	}

	.pb-dev-btn[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.pb-ver,
	.pb-icon,
	.pb-console-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 4px;
		height: 30px;
		padding: 0 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		text-decoration: none;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pb-icon {
		width: 30px;
		padding: 0;
		flex-shrink: 0;
	}

	.pb-share-btn,
	.pb-export-btn {
		flex-shrink: 0;
	}

	.pb-console-btn[data-open='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.pb-console-btn[data-err='true'] {
		border-color: color-mix(in oklab, var(--nv-danger) 40%, var(--nv-border));
		color: var(--nv-danger);
	}

	.pb-err-count {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.pb-ver:not(:disabled):active,
	.pb-icon:not(:disabled):active,
	.pb-console-btn:not(:disabled):active,
	.pb-publish:not(:disabled):active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.pb-tab:hover,
		.pb-dev-btn:hover {
			color: var(--nv-text);
		}

		.pb-ver:hover,
		.pb-icon:hover,
		.pb-console-btn:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}

		.pb-publish:not(:disabled):hover {
			filter: brightness(1.06);
		}
	}

	.pb-ver-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 240px;
	}

	.pb-ver-item {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 44px;
		padding: 8px 12px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease;
	}

	.pb-ver-item[data-current='true'] {
		background: var(--nv-accent-soft);
	}

	@media (hover: hover) and (pointer: fine) {
		.pb-ver-item:hover {
			background: var(--nv-surface-hover);
		}
	}

	.pb-ver-code {
		padding: 4px 8px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		flex-shrink: 0;
	}

	.pb-ver-copy {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 0;
	}

	.pb-ver-summary {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-control);
		font-weight: 500;
	}

	.pb-ver-time {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.pb-publish {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 4px;
		height: 32px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			opacity var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pb-publish:disabled {
		opacity: 0.52;
		cursor: not-allowed;
	}

	.pb-count {
		padding: 0 8px;
		border-radius: var(--nv-r-pill);
		background: oklch(0 0 0 / 0.18);
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
	}

	.pb-spin {
		width: 13px;
		height: 13px;
		flex-shrink: 0;
		border-radius: 50%;
		border: 2px solid currentColor;
		border-inline-end-color: transparent;
		opacity: 0.85;
	}

	@media (prefers-reduced-motion: no-preference) {
		.pb-spin {
			animation: pb-spin 0.8s linear infinite;
		}
	}

	@keyframes pb-spin {
		to {
			rotate: 1turn;
		}
	}

	@container (max-width: 680px) {
		.pb-shell[data-surface='flush'] .pb-desk {
			padding: 0 8px;
			gap: 8px;
		}

		.pb-shell[data-surface='flush'] .pb-right {
			gap: 8px;
		}

		.pb-shell[data-surface='flush'] .pb-tabs {
			padding: 2px;
		}

		.pb-shell[data-surface='flush'] .pb-tab {
			padding: 0 6px;
			gap: 4px;
			font-size: var(--nv-text-sm);
		}

		.pb-shell[data-surface='flush'] .pb-dev-btn {
			width: 26px;
			height: 26px;
		}

		.pb-shell[data-surface='flush'] .pb-ver {
			padding: 0 8px;
			font-size: var(--nv-text-sm);
		}

		.pb-shell[data-surface='flush'] .pb-publish :global(.nv-btn) {
			padding-inline: 8px;
			gap: 4px;
			font-size: var(--nv-text-sm);
		}
	}

	@container (max-width: 560px) {
		.pb-shell[data-surface='flush'] .pb-ver,
		.pb-shell[data-surface='flush'] .pb-device,
		.pb-shell[data-surface='flush'] .pb-share-btn,
		.pb-shell[data-surface='flush'] .pb-export-btn {
			display: none;
		}

		.pb-shell[data-surface='flush'] .pb-desk {
			padding: 0 8px;
			gap: 4px;
		}

		.pb-shell[data-surface='flush'] .pb-right {
			gap: 4px;
		}

		.pb-shell[data-surface='flush'] .pb-presence {
			margin-inline-end: 0;
		}

		.pb-shell[data-surface='flush'] .pb-tab {
			padding: 0 6px;
		}

		.pb-shell[data-surface='flush'] .pb-publish :global(.nv-btn) {
			padding-inline: 8px;
			gap: 4px;
			font-size: var(--nv-text-sm);
		}
	}

	@container (max-width: 560px) {
		.pb-shell[data-surface='card'] .pb-desk {
			display: none;
		}

		.pb-shell[data-surface='card'] .pb-mobile {
			display: flex;
			flex-direction: column;
			gap: 8px;
			padding: 8px;
		}

		.pb-m-top {
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 8px;
			min-width: 0;
		}

		.pb-m-id {
			display: flex;
			flex: 1;
			min-width: 0;
			align-items: center;
			gap: 4px;
		}

		.pb-m-actions {
			display: flex;
			flex-shrink: 0;
			align-items: center;
			gap: 8px;
		}

		.pb-m-back,
		.pb-m-tool {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			min-width: 44px;
			min-height: 44px;
			flex-shrink: 0;
			border-radius: var(--nv-r-md);
			color: var(--nv-text-2);
			text-decoration: none;
			cursor: pointer;
			touch-action: manipulation;
			user-select: none;
			-webkit-user-select: none;
			transition:
				background var(--nv-dur-fast) ease,
				transform var(--nv-dur-fast) var(--nv-ease-out);
		}

		.pb-m-back {
			border: 0;
			background: transparent;
		}

		.pb-m-tool {
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
		}

		.pb-m-back:not(:disabled):active,
		.pb-m-tool:not(:disabled):active,
		.pb-m-console:not(:disabled):active {
			transform: scale(0.96);
		}

		.pb-m-name {
			min-width: 0;
			flex: 1;
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
			font-size: var(--nv-text-body);
			font-weight: var(--nv-weight-medium, 500);
			color: var(--nv-text);
		}

		.pb-publish {
			height: auto;
			min-height: 44px;
			padding: 0 12px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.pb-m-seg-row {
			display: flex;
			align-items: center;
			gap: 8px;
			min-width: 0;
		}

		.pb-m-seg {
			display: grid;
			flex: 1;
			min-width: 0;
			grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
			gap: 4px;
			padding: 4px;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-rail);
		}

		.pb-m-seg-btn {
			min-height: 44px;
			min-width: 0;
			padding: 0 8px;
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
			border-radius: calc(var(--nv-r-md) - 3px);
			border: 1px solid transparent;
			background: transparent;
			color: var(--nv-text-3);
			font-size: var(--nv-text-control);
			font-weight: 500;
			cursor: pointer;
			touch-action: manipulation;
			user-select: none;
			-webkit-user-select: none;
			transition:
				background var(--nv-dur-fast) ease,
				color var(--nv-dur-fast) ease;
		}

		.pb-m-seg-btn[aria-selected='true'] {
			border-color: var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text);
			font-weight: var(--nv-weight-medium, 500);
		}

		.pb-m-console {
			position: relative;
			display: inline-flex;
			align-items: center;
			justify-content: center;
			gap: 4px;
			min-width: 44px;
			min-height: 44px;
			padding: 0 12px;
			flex-shrink: 0;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text-2);
			cursor: pointer;
			touch-action: manipulation;
			user-select: none;
			-webkit-user-select: none;
		}

		.pb-m-console[data-open='true'] {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}

		.pb-m-console[data-err='true'] {
			border-color: color-mix(in oklab, var(--nv-danger) 40%, var(--nv-border));
			color: var(--nv-danger);
		}

		.pb-m-err-badge {
			font-size: var(--nv-text-meta);
			font-weight: var(--nv-weight-medium, 500);
			font-variant-numeric: tabular-nums;
		}

		.pb-m-dot {
			position: absolute;
			top: 8px;
			right: 8px;
			width: 6px;
			height: 6px;
			border-radius: var(--nv-r-pill);
			background: var(--nv-accent);
		}

		.pb-m-presence {
			width: 100%;
			min-width: 0;
		}

		.pb-banner {
			padding: 8px;
		}
	}

	@container (max-width: 340px) {
		.pb-publish {
			padding: 0 8px;
		}
	}
</style>
