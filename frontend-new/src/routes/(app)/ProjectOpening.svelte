<script lang="ts">
	import '$lib/ui/tokens.css';
	import { ChevronLeft, Eye, LayoutGrid, MessageSquare, Plus, SquareTerminal } from '@lucide/svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { m } from '$lib/paraglide/messages';
	import { opening } from '$lib/projects/opening.svelte';
	import AppShell from '$lib/ui/shells/AppShell.svelte';
	import AppSpine from '$lib/ui/blocks/AppSpine.svelte';
	import PreviewBar from '$lib/ui/blocks/PreviewBar.svelte';
	import AuraChatComposer from '$lib/chat/AuraChatComposer.svelte';
	import WorkspaceModeSwitch from '$lib/ui/blocks/WorkspaceModeSwitch.svelte';
	import SplitPane from './projects/[id]/components/SplitPane.svelte';
	import PreviewStage from './projects/[id]/components/PreviewStage.svelte';
	import type { Theme } from '$lib/theme';

	type Props = { text: string; theme: Theme };

	let { text, theme }: Props = $props();

	const shade = $derived(
		theme === 'light' || theme === 'dark'
			? theme
			: typeof window !== 'undefined' && window.matchMedia('(prefers-color-scheme: light)').matches
				? 'light'
				: 'dark',
	);
	const phoneMq = new MediaQuery('(max-width: 768px)', false);
	const desktopMq = new MediaQuery('(min-width: 1024px)', true);
	const isMobile = $derived(phoneMq.current);
	const isDesktop = $derived(desktopMq.current);
	const chatWidth = $derived(isDesktop ? 350 : 320);
	const composerPlaceholder = $derived(isMobile ? m.ws_ask_koda() : m.ws_ask_koda_long());
</script>

<div class="po-root" data-nv-root data-theme={shade} data-project-opening>
	{#if isMobile}
		<div class="po-mobile">
			<header class="po-m-bar">
				<div class="po-m-top">
					<div class="po-m-id">
						<span class="po-m-icon-btn" aria-hidden="true">
							<Icon icon={ChevronLeft} size={18} />
						</span>
						<Mascot agent="koda" size={20} live mood="thinking" />
						<h1 class="po-m-title">{m.projects_phone_new_title()}</h1>
					</div>
					<span class="po-m-icon-btn" aria-hidden="true">
						<Icon icon={LayoutGrid} size={16} />
					</span>
				</div>
				<div class="po-m-seg-row">
					<div class="po-m-switch" role="presentation">
						<span class="po-m-switch-btn" data-active="true">
							<Icon icon={MessageSquare} size={14} />
							<span>{m.ws_chat()}</span>
						</span>
						<span class="po-m-switch-btn">
							<Icon icon={Eye} size={14} />
							<span>{m.workspace_preview()}</span>
						</span>
					</div>
					<span class="po-m-icon-btn" aria-hidden="true">
						<Icon icon={SquareTerminal} size={15} />
					</span>
				</div>
			</header>

			<section class="po-m-chat" aria-label={m.workspace_chat()}>
				<div class="po-thread">
					<p class="po-said">{text}</p>
					<p class="po-line" role="status">
						<Mascot agent="koda" size={20} live mood="thinking" />
						<span>{m.opening_koda_reading()}</span>
					</p>
				</div>
				<div class="po-composer">
					<AuraChatComposer
						phone
						layout="stacked"
						bind:value={opening.draft}
						placeholder={composerPlaceholder}
						models={[]}
						onsend={() => {}}
					/>
				</div>
			</section>

			<div data-opening-stage hidden></div>
		</div>
	{:else}
		<AppShell railOpen={isDesktop} railLabel={m.workspace_tools()} spineLabel="Primary navigation">
			{#snippet spine()}
				<AppSpine
					active="projects"
					streaming={true}
					labels={{
						appName: m.app_name(),
						home: m.nav_home(),
						chats: m.nav_chats(),
						schedule: m.nav_schedule(),
						projects: m.workspace_back(),
						inbox: m.nav_inbox(),
					}}
				/>
			{/snippet}

			{#snippet rail()}
				<div class="po-rail-head">
					<WorkspaceModeSwitch active="app" />
				</div>
				<div class="po-rail-body">
					<span class="po-rail-create" aria-hidden="true">
						<Icon icon={Plus} size={14} />
						<span>{m.projects_phone_new_title()}</span>
					</span>
				</div>
			{/snippet}

			{#snippet topbar()}
				<header class="po-topbar" style:--po-chat-w={`${chatWidth}px`}>
					<div class="po-topbar-left">
						<div class="po-bar-who">
							<span class="po-tools-icon" aria-hidden="true">
								<Icon icon={LayoutGrid} size={15} />
							</span>
							<Mascot agent="koda" size={20} live mood="thinking" />
							<span class="po-project-name">{m.projects_phone_new_title()}</span>
						</div>
					</div>
					<div class="po-topbar-right">
						<PreviewBar
							surface="flush"
							tabRole="radio"
							tabsAriaLabel={m.workspace_views()}
							tabLabels={{
								preview: m.workspace_preview(),
								code: m.workspace_code(),
								design: m.workspace_design(),
							}}
							tabs={['preview', 'code', 'design']}
							activeTab="preview"
							showDeviceToggle={false}
							showVersion={false}
							showShare={false}
							showExport={true}
							exportLabel={m.workspace_export()}
						>
							{#snippet publishAction()}{/snippet}
						</PreviewBar>
					</div>
				</header>
			{/snippet}

			<div class="po-split-wrap">
				<SplitPane
					width={chatWidth}
					min={270}
					max={620}
					defaultWidth={350}
					stageMin={360}
					mobilePane="leading"
					leadingLabel={m.workspace_chat()}
					trailingLabel={m.workspace_preview()}
				>
					{#snippet leading()}
						<div class="po-chat">
							<div class="po-thread">
								<p class="po-said">{text}</p>
								<p class="po-line" role="status">
									<Mascot agent="koda" size={20} live mood="thinking" />
									<span>{m.opening_koda_reading()}</span>
								</p>
							</div>
							<div class="po-composer">
								<AuraChatComposer
									layout="stacked"
									bind:value={opening.draft}
									placeholder={composerPlaceholder}
									models={[]}
									onsend={() => {}}
								/>
							</div>
						</div>
					{/snippet}

					{#snippet trailing()}
						<div class="po-stage" data-opening-stage>
							<PreviewStage
								title={m.projects_phone_new_title()}
								sandboxOn={true}
								sandboxPhase="building"
								state="empty"
								shownUrl={m.workspace_preview_sandbox()}
								showAddressBar={true}
								showDeviceSwitch={false}
								emptyTitle={m.sandbox_building_title()}
								emptyDetail={m.sandbox_building_body()}
							/>
						</div>
					{/snippet}
				</SplitPane>
			</div>
		</AppShell>
	{/if}
</div>

<style>
	.po-root {
		position: fixed;
		inset: 0;
		z-index: 60;
		display: flex;
		flex-direction: column;
		background: var(--nv-rail);
		color: var(--nv-text);
	}

	.po-rail-head {
		padding: 12px 10px 8px;
	}

	.po-rail-body {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 4px 10px;
	}

	.po-rail-create {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		height: 36px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 13px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.po-topbar {
		box-sizing: border-box;
		display: grid;
		grid-template-columns: calc(var(--po-chat-w, 350px) + 1px) minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr);
		height: var(--nv-topbar-h);
		min-height: 52px;
		flex-shrink: 0;
		align-items: stretch;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
		min-width: 0;
	}

	.po-topbar-left {
		box-sizing: border-box;
		display: flex;
		height: 100%;
		min-width: 0;
		align-items: center;
		padding: 0 12px 0 16px;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.po-bar-who {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 8px;
	}

	.po-tools-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
	}

	.po-project-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 14px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.po-topbar-right {
		display: flex;
		min-width: 0;
		align-items: center;
	}

	.po-split-wrap {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
	}

	.po-chat {
		display: flex;
		height: 100%;
		min-height: 0;
		flex-direction: column;
		background: var(--nv-bg);
	}

	.po-stage {
		display: flex;
		height: 100%;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
	}

	.po-thread {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 20px;
		overflow-y: auto;
		padding: 20px 16px;
	}

	.po-said {
		align-self: flex-end;
		max-width: min(100%, 560px);
		margin: 0;
		padding: 11px 14px;
		border: 1px solid var(--nv-border);
		border-radius: 16px 16px 4px 16px;
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: 14px;
		line-height: 1.5;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.po-line {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		color: var(--nv-text-2);
		font-size: 14px;
	}

	.po-composer {
		flex-shrink: 0;
		padding: 0 12px calc(12px + env(safe-area-inset-bottom, 0px));
	}

	.po-mobile {
		display: flex;
		height: 100dvh;
		width: 100%;
		flex-direction: column;
		background: var(--nv-bg);
	}

	.po-m-bar {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 8px;
		padding: calc(8px + env(safe-area-inset-top, 0px)) 12px 10px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.po-m-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		min-height: 36px;
	}

	.po-m-id {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 8px;
	}

	.po-m-title {
		margin: 0;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 15px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.po-m-icon-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border-radius: var(--nv-r-md);
		color: var(--nv-text-2);
	}

	.po-m-seg-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.po-m-switch {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		flex: 1;
		padding: 3px;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
	}

	.po-m-switch-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 32px;
		padding: 0 10px;
		border-radius: calc(var(--nv-r-md) - 2px);
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.po-m-switch-btn[data-active='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.po-m-chat {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
	}

	.po-m-chat .po-said {
		max-width: min(84%, 300px);
		font-size: 15px;
		line-height: 1.45;
	}
</style>
