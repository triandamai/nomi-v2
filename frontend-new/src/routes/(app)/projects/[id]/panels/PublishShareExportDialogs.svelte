<script lang="ts">
	import {
		Check,
		Copy,
		Database,
		Download,
		GitBranch,
		Image,
		KeyRound,
		Mail,
		MessageCircle,
		Rocket,
		Send,
		Share2,
		Square,
		Users,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ExportSummary } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import ProgressBlock from '$lib/ui/blocks/ProgressBlock.svelte';
	import { formatBytes, sanitizeUiError } from './plainError';

	export type PublishAllowance = {
		used: number;
		limit: number;
		periodLabel?: string;
	};

	export type PublishProgressInfo = {
		step?: string;
		elapsed?: string;
		progress?: number;
	};

	export type PublishShareExportDialogsProps = {
		projectId: string;
		projectName: string;
		liveUrl?: string | null;
		shownUrl?: string | null;
		liveNumber?: number | null;
		nextNumber: number;
		unpublishedChanges: number | null;
		publishStateKind?: 'ready' | 'failed' | 'publishing' | 'idle' | 'off';
		buildAllowance?: PublishAllowance | null;
		confirmPublishOpen?: boolean;
		publishing?: boolean;
		publishProgress?: PublishProgressInfo | null;
		cancellingPublish?: boolean;
		onClosePublish?: () => void;
		onConfirmPublish?: () => void;
		onStopPublish?: () => void;
		shareOpen?: boolean;
		sharePreview?: { title: string; description?: string; image?: string };
		showcased?: boolean;
		canEditShowcase?: boolean;
		onCloseShare?: () => void;
		onToggleShowcase?: (next: boolean) => void;
		onEditSeo?: () => void;
		onInvitePeople?: () => void;
		exportOpen?: boolean;
		exportSummary?: ExportSummary | null;
		exportLoading?: boolean;
		onCloseExport?: () => void;
		onDownloadZip?: () => void;
		onOpenGithubPush?: () => void;
		githubPushOpen?: boolean;
		repo?: string;
		createRepo?: boolean;
		privateRepo?: boolean;
		pushError?: string | null;
		pushing?: boolean;
		pushStage?: string | null;
		onRepoChange?: (value: string) => void;
		onCreateRepoChange?: (checked: boolean) => void;
		onPrivateRepoChange?: (checked: boolean) => void;
		onCloseGithubPush?: () => void;
		onPushGithub?: () => void;
		class?: string;
	};

	const REPO_PATTERN = /^([\w.-]+\/[\w.-]+|https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/?)$/;

	let {
		projectId,
		projectName,
		liveUrl = null,
		shownUrl = null,
		liveNumber = null,
		nextNumber,
		unpublishedChanges,
		publishStateKind = 'ready',
		buildAllowance = null,
		confirmPublishOpen = false,
		publishing = false,
		publishProgress = null,
		cancellingPublish = false,
		onClosePublish,
		onConfirmPublish,
		onStopPublish,
		shareOpen = false,
		sharePreview,
		showcased = false,
		canEditShowcase = false,
		onCloseShare,
		onToggleShowcase,
		onEditSeo,
		onInvitePeople,
		exportOpen = false,
		exportSummary = null,
		exportLoading = false,
		onCloseExport,
		onDownloadZip,
		onOpenGithubPush,
		githubPushOpen = false,
		repo = $bindable(''),
		createRepo = $bindable(true),
		privateRepo = $bindable(true),
		pushError = null,
		pushing = false,
		pushStage = null,
		onRepoChange,
		onCreateRepoChange,
		onPrivateRepoChange,
		onCloseGithubPush,
		onPushGithub,
		class: className = '',
	}: PublishShareExportDialogsProps = $props();

	let copiedShare = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;
	let repoValidationError = $state<string | null>(null);

	const displayHost = $derived(
		shownUrl ?? (liveUrl ? liveUrl.replace(/^https?:\/\//, '').replace(/\/$/, '') : ''),
	);
	const encodedUrl = $derived(liveUrl ? encodeURIComponent(liveUrl) : '');

	const publishDialogTitle = $derived.by(() => {
		if (publishStateKind === 'failed') return m.deploy_confirm_retry();
		if (unpublishedChanges === 1) return m.deploy_confirm_one();
		if (unpublishedChanges !== null && unpublishedChanges > 1) {
			return m.deploy_confirm({ count: unpublishedChanges });
		}
		return m.deploy_confirm_retry();
	});

	const publishDialogSubtitle = $derived(
		liveUrl && displayHost
			? m.deploy_confirm_body({ address: displayHost, number: nextNumber })
			: m.deploy_confirm_first({ number: nextNumber }),
	);

	const repoSummaryText = $derived.by(() => {
		if (exportLoading || !exportSummary) return m.export_reading();
		const size = formatBytes(exportSummary.bytes);
		return exportSummary.files === 1
			? m.export_holds_one({ size })
			: m.export_holds({ files: exportSummary.files, size });
	});

	const activeRepoError = $derived(
		repoValidationError ?? (pushError ? sanitizeUiError(pushError, m.action_failed()) : undefined),
	);

	async function copyShareUrl() {
		if (!liveUrl) return;
		try {
			await navigator.clipboard.writeText(liveUrl);
			copiedShare = true;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				copiedShare = false;
			}, 1600);
		} catch {
			copiedShare = false;
		}
	}

	function handleGithubSubmit(event: SubmitEvent) {
		event.preventDefault();
		const cleaned = repo.trim();
		if (!REPO_PATTERN.test(cleaned)) {
			repoValidationError = m.github_repo_rule();
			return;
		}
		repoValidationError = null;
		onPushGithub?.();
	}

	function trackScrollFade(node: HTMLElement) {
		const scroller = node.closest('.nv-dlg-body') as HTMLElement | null;
		const panel = node.closest('.nv-dlg-panel') as HTMLElement | null;
		if (!scroller || !panel) return;
		const sync = () => {
			const hasMore = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight > 4;
			if (hasMore) {
				panel.setAttribute('data-pse-more', 'true');
			} else {
				panel.removeAttribute('data-pse-more');
			}
		};
		sync();
		scroller.addEventListener('scroll', sync, { passive: true });
		window.addEventListener('resize', sync);
		const observer = new ResizeObserver(sync);
		observer.observe(node);
		observer.observe(scroller);
		return () => {
			scroller.removeEventListener('scroll', sync);
			window.removeEventListener('resize', sync);
			observer.disconnect();
			panel.removeAttribute('data-pse-more');
		};
	}
</script>

<div class={`pse-root ${className}`.trim()}>
	<Dialog
		open={confirmPublishOpen}
		title={publishDialogTitle}
		subtitle={publishDialogSubtitle}
		size="md"
		onclose={onClosePublish}
	>
		<div class="pse-body" data-pse-body="" {@attach trackScrollFade}>
			{#if publishing || publishProgress}
				<ProgressBlock
					kind="task"
					agent="koda"
					title={m.deploy_number({ number: nextNumber })}
					detail={publishProgress?.step ?? m.projects_deploy_sheet_time()}
					status="running"
					statusLabel={m.deploy_state_running()}
					progress={publishProgress?.progress}
					eta={publishProgress?.elapsed}
				/>
			{:else}
				<div class="pse-summary-list">
					<div class="pse-summary-row">
						<span class="pse-summary-key">Target release</span>
						<Badge tone="accent">#{nextNumber}</Badge>
					</div>
					<div class="pse-summary-row">
						<span class="pse-summary-key">Changes</span>
						<span class="pse-summary-val">
							{unpublishedChanges === 0
								? 'Up to date'
								: unpublishedChanges === null
									? m.deploy_confirm_retry()
									: unpublishedChanges === 1
										? '1 change'
										: `${unpublishedChanges} changes`}
						</span>
					</div>
					{#if buildAllowance}
						<div class="pse-summary-row">
							<span class="pse-summary-key">Build allowance</span>
							<span class="pse-summary-val">
								{Math.max(0, buildAllowance.limit - buildAllowance.used)} of {buildAllowance.limit} left
								{#if buildAllowance.periodLabel} · {buildAllowance.periodLabel}{/if}
							</span>
						</div>
					{/if}
				</div>
				{#if liveNumber}
					<p class="pse-meta">{m.deploy_confirm_note({ number: liveNumber })}</p>
				{/if}
			{/if}
		</div>

		{#snippet footer()}
			{#if (publishing || publishProgress) && onStopPublish}
				<div class="pse-foot" data-count="2">
					<Button variant="ghost" size="sm" onclick={onClosePublish}>
						<span>{m.action_close()}</span>
					</Button>
					<Button variant="danger" size="sm" loading={cancellingPublish} onclick={onStopPublish}>
						<Icon icon={Square} size={12} />
						<span>Stop publish</span>
					</Button>
				</div>
			{:else}
				<div class="pse-foot" data-count="2">
					<Button variant="ghost" size="sm" onclick={onClosePublish}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button variant="primary" size="sm" loading={publishing} onclick={onConfirmPublish}>
						<Icon icon={Rocket} size={13} />
						<span>{m.deploy_publish_as({ number: nextNumber })}</span>
					</Button>
				</div>
			{/if}
		{/snippet}
	</Dialog>

	{#if liveUrl}
		<Dialog
			open={shareOpen}
			title={m.pb_share_title({ name: projectName })}
			subtitle={m.pb_share_subtitle()}
			size="md"
			onclose={onCloseShare}
		>
			<div class="pse-body" data-pse-body="" data-pse-share="" {@attach trackScrollFade}>
				<div class="pse-link-bar">
					<span class="pse-link-host">{displayHost}</span>
					<Button variant="secondary" size="sm" onclick={() => void copyShareUrl()}>
						<span class="pse-copy-stack" aria-hidden="true">
							<span class="pse-copy-glyph" data-shown={!copiedShare ? 'true' : undefined}>
								<Icon icon={Copy} size={13} />
							</span>
							<span class="pse-copy-glyph" data-shown={copiedShare ? 'true' : undefined}>
								<Icon icon={Check} size={13} />
							</span>
						</span>
						<span>{m.build_copy_link()}</span>
					</Button>
				</div>

				{#if sharePreview}
					<div class="pse-og-card">
						<div class="pse-og-main">
							{#if sharePreview.image}
								<img src={sharePreview.image} alt="" class="pse-og-thumb" />
							{:else}
								<span class="pse-og-empty" aria-hidden="true">
									<Icon icon={Image} size={18} />
								</span>
							{/if}
							<div class="pse-og-copy">
								<span class="pse-meta pse-og-host">{displayHost}</span>
								<span class="pse-og-title">{sharePreview.title}</span>
								{#if sharePreview.description}
									<span class="pse-og-desc">{sharePreview.description}</span>
								{/if}
							</div>
						</div>
						{#if onEditSeo}
							<button type="button" class="pse-og-edit-strip" onclick={onEditSeo}>
								{m.bshare_edit_preview()}
							</button>
						{/if}
					</div>
				{/if}

				{#if onToggleShowcase}
					<div class="pse-vis-row">
						<div class="pse-vis-copy">
							<span class="pse-row-title">{m.bshare_who()}</span>
							<span class="pse-meta">{m.bshare_who_help()}</span>
						</div>
						<Segmented
							ariaLabel={m.bshare_who()}
							size="sm"
							value={showcased ? 'public' : 'unlisted'}
							options={[
								{ value: 'public', label: m.bshare_public() },
								{ value: 'unlisted', label: m.bshare_unlisted() },
							]}
							onchange={(val) => {
								if (canEditShowcase) onToggleShowcase(val === 'public');
							}}
						/>
					</div>
				{/if}

				{#if onInvitePeople}
					<div class="pse-invite-card">
						<div class="pse-vis-copy">
							<span class="pse-invite-head">
								<span class="pse-invite-icon" aria-hidden="true">
									<Icon icon={Users} size={15} />
								</span>
								<span class="pse-row-title">{m.bshare_together()}</span>
							</span>
							<span class="pse-meta">{m.bshare_together_help({ name: 'Koda' })}</span>
						</div>
						<Button variant="secondary" size="sm" onclick={onInvitePeople}>
							<span>{m.bshare_invite()}</span>
						</Button>
					</div>
				{/if}

				<div class="pse-targets-sec">
					<span class="pse-sec-label">{m.bshare_send_to()}</span>
					<div class="pse-targets">
						<a
							href={`https://wa.me/?text=${encodedUrl}`}
							target="_blank"
							rel="noopener noreferrer"
							class="pse-target-link"
						>
							<Icon icon={MessageCircle} size={14} />
							<span>WhatsApp</span>
						</a>
						<a
							href={`https://t.me/share/url?url=${encodedUrl}`}
							target="_blank"
							rel="noopener noreferrer"
							class="pse-target-link"
						>
							<Icon icon={Send} size={14} />
							<span>Telegram</span>
						</a>
						<a
							href={`https://x.com/intent/post?url=${encodedUrl}`}
							target="_blank"
							rel="noopener noreferrer"
							class="pse-target-link"
						>
							<Icon icon={Share2} size={14} />
							<span>X</span>
						</a>
						<a href={`mailto:?body=${encodedUrl}`} class="pse-target-link">
							<Icon icon={Mail} size={14} />
							<span>{m.share_mail()}</span>
						</a>
					</div>
				</div>
			</div>

			{#snippet footer()}
				<div class="pse-foot" data-count="1">
					<Button variant="primary" size="sm" onclick={onCloseShare}>
						<span>{m.action_done()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>
	{/if}

	<Dialog
		open={exportOpen}
		title={m.export_title({ project: projectName })}
		subtitle={m.pb_export_sub()}
		size="md"
		onclose={onCloseExport}
	>
		<div class="pse-body" data-pse-body="" {@attach trackScrollFade}>
			<span class="pse-sec-label">{m.export_included()}</span>
			<ul class="pse-export-list">
				<li class="pse-export-row">
					<span class="pse-export-icon" aria-hidden="true"><Icon icon={GitBranch} size={15} /></span>
					<div class="pse-export-copy">
						<span class="pse-row-title">{m.export_repo()}</span>
						<span class="pse-meta">{repoSummaryText}</span>
					</div>
					<span class="pse-export-ok" aria-hidden="true"><Icon icon={Check} size={14} /></span>
				</li>
				{#if exportSummary && exportSummary.database !== 'none'}
					<li class="pse-export-row">
						<span class="pse-export-icon" aria-hidden="true"><Icon icon={Database} size={15} /></span>
						<div class="pse-export-copy">
							<span class="pse-row-title">{m.export_db()}</span>
							<span class="pse-meta">{m.export_database({ kind: exportSummary.database })}</span>
						</div>
						<span class="pse-export-ok" aria-hidden="true"><Icon icon={Check} size={14} /></span>
					</li>
				{/if}
				{#if exportSummary?.env.length}
					<li class="pse-export-row">
						<span class="pse-export-icon" aria-hidden="true"><Icon icon={KeyRound} size={15} /></span>
						<div class="pse-export-copy">
							<span class="pse-row-title">{m.export_env()}</span>
							<span class="pse-meta">{exportSummary.env.join(' · ')}</span>
						</div>
						<span class="pse-export-ok" aria-hidden="true"><Icon icon={Check} size={14} /></span>
					</li>
				{/if}
			</ul>
			{#if exportSummary?.env.length}
				<p class="pse-meta">{m.export_env_note()}</p>
			{/if}
		</div>

		{#snippet footer()}
			<div class="pse-foot" data-count="2">
				<Button variant="secondary" size="sm" onclick={onOpenGithubPush}>
					<Icon icon={GitBranch} size={13} />
					<span>{m.export_github()}</span>
				</Button>
				{#if onDownloadZip}
					<Button variant="primary" size="sm" onclick={onDownloadZip}>
						<Icon icon={Download} size={13} />
						<span>{m.export_zip()}</span>
					</Button>
				{:else}
					<Button variant="primary" size="sm" href={`/projects/${projectId}/export`}>
						<Icon icon={Download} size={13} />
						<span>{m.export_zip()}</span>
					</Button>
				{/if}
			</div>
		{/snippet}
	</Dialog>

	<Dialog
		open={githubPushOpen}
		title={m.github_title()}
		subtitle={m.github_body()}
		size="md"
		onclose={onCloseGithubPush}
	>
		<form id="pse-gh-form" class="pse-body" data-pse-body="" {@attach trackScrollFade} onsubmit={handleGithubSubmit} novalidate>
			{#if pushing}
				<ProgressBlock
					kind="task"
					agent="koda"
					title={m.github_title()}
					detail={pushStage ?? repo}
					status="running"
					statusLabel="Pushing"
				/>
			{/if}

			<Input
				name="repo"
				label={m.github_repo()}
				bind:value={repo}
				placeholder={`owner/${projectName}`}
				autocomplete="off"
				error={activeRepoError}
				oninput={(val) => {
					repoValidationError = null;
					onRepoChange?.(val);
				}}
			/>

			<Checkbox
				label={m.github_create()}
				bind:checked={createRepo}
				onchange={(val) => onCreateRepoChange?.(val)}
			/>

			<Checkbox
				label={m.github_private()}
				bind:checked={privateRepo}
				onchange={(val) => onPrivateRepoChange?.(val)}
			/>

			<p class="pse-meta">
				{m.github_note()}
				<a href="/settings/connections" class="pse-link">{m.github_connections()}</a>
			</p>
		</form>

		{#snippet footer()}
			<div class="pse-foot" data-count="2">
				<Button variant="ghost" size="sm" onclick={onCloseGithubPush}>
					<span>{m.action_cancel()}</span>
				</Button>
				<Button
					type="submit"
					form="pse-gh-form"
					variant="primary"
					size="sm"
					loading={pushing}
					disabled={!repo.trim()}
				>
					<span>{m.github_push()}</span>
				</Button>
			</div>
		{/snippet}
	</Dialog>
</div>

<style>
	.pse-root {
		display: contents;
	}

	.pse-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		overscroll-behavior: contain;
	}

	.pse-body[data-pse-share] {
		gap: 16px;
	}

	.pse-summary-list {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.pse-summary-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px;
		border-bottom: 1px solid var(--nv-border);
	}

	.pse-summary-row:last-child {
		border-bottom: 0;
	}

	.pse-summary-key {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.pse-summary-val {
		font-size: var(--nv-text-body);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.pse-meta {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
		overflow-wrap: anywhere;
	}

	.pse-link-bar {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 4px 4px 4px 12px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.pse-link-bar :global(.nv-btn) {
		border-radius: var(--nv-r-sm);
	}

	.pse-link-host {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: inherit;
		font-size: var(--nv-text-control);
		font-weight: 500;
		color: var(--nv-text);
	}

	.pse-copy-stack {
		display: grid;
		place-items: center;
	}

	.pse-copy-glyph {
		grid-area: 1 / 1;
		display: inline-flex;
		opacity: 0;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.pse-copy-glyph[data-shown='true'] {
		opacity: 1;
	}

	.pse-og-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.pse-og-main {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		min-width: 0;
	}

	.pse-og-thumb,
	.pse-og-empty {
		width: 48px;
		height: 48px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		object-fit: cover;
		background: var(--nv-surface);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.pse-og-empty {
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--nv-text-3);
	}

	.pse-og-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		justify-content: center;
		gap: 0;
	}

	.pse-og-host {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pse-og-title {
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pse-og-desc {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pse-og-edit-strip {
		display: flex;
		align-items: center;
		width: 100%;
		min-height: 36px;
		padding: 0 12px;
		border: 0;
		border-top: 1px solid var(--nv-border);
		background: transparent;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-2);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.pse-og-edit-strip:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.pse-og-edit-strip:active {
		background: var(--nv-surface-hover);
	}

	.pse-og-edit-strip:focus-visible {
		outline-offset: -2px;
	}

	.pse-vis-row,
	.pse-invite-card {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-top: 12px;
		border-top: 1px solid var(--nv-border);
	}

	.pse-invite-head {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.pse-invite-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.pse-vis-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.pse-row-title {
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
	}

	.pse-targets-sec {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding-top: 12px;
		border-top: 1px solid var(--nv-border);
	}

	.pse-sec-label {
		font-size: var(--nv-text-meta);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--nv-text-3);
	}

	.pse-targets {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 8px;
	}

	.pse-target-link {
		display: inline-flex;
		min-width: 0;
		align-items: center;
		justify-content: center;
		gap: 4px;
		min-height: 36px;
		padding: 0 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		font-weight: 500;
		text-decoration: none;
		white-space: nowrap;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pse-target-link :global(svg) {
		flex-shrink: 0;
	}

	@media (hover: hover) and (pointer: fine) {
		.pse-target-link:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.pse-target-link:active {
		transform: scale(0.96);
	}

	.pse-export-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.pse-export-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border-bottom: 1px solid var(--nv-border);
	}

	.pse-export-row:last-child {
		border-bottom: 0;
	}

	.pse-export-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.pse-export-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.pse-export-ok {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	.pse-link {
		color: var(--nv-accent-text);
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.pse-foot {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		width: 100%;
	}

	:global(.nv-dlg-panel:has([data-pse-body]) .nv-btn[data-variant='primary']:disabled) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border);
		color: var(--nv-text-3);
		opacity: 1;
	}

	:global([data-nv-root][data-theme='dark']) .pse-summary-list,
	:global([data-nv-root][data-theme='dark']) .pse-export-list,
	:global([data-nv-root][data-theme='dark']) .pse-og-card,
	:global([data-nv-root][data-theme='dark']) .pse-target-link {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
	}

	:global([data-nv-root][data-theme='dark']) .pse-vis-row :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	@media (hover: hover) and (pointer: fine) {
		.pse-target-link:hover,
		.pse-og-edit-strip:hover {
			background: var(--nv-surface-hover);
		}
	}

	@media (max-width: 640px) {
		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-body])) {
			display: flex;
			flex-direction: column;
			max-height: 88dvh;
			border-radius: 20px 20px 0 0;
			overflow: hidden;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-body]) .nv-dlg-grab-wrap),
		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-body]) .nv-dlg-head) {
			flex-shrink: 0;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-body]) .nv-dlg-body) {
			flex: 1 1 auto;
			min-height: 0;
			overflow-y: auto;
			-webkit-overflow-scrolling: touch;
			overscroll-behavior: contain;
			padding: 12px 16px 24px;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-body]) .nv-dlg-foot) {
			position: sticky;
			bottom: 0;
			z-index: 2;
			flex-shrink: 0;
			border-top: 1px solid var(--nv-border);
			background: var(--nv-elevated);
			padding: 12px 16px max(16px, env(safe-area-inset-bottom, 0px));
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-body]) .nv-dlg-foot::before) {
			content: '';
			position: absolute;
			inset-inline: 0;
			bottom: calc(100% + 1px);
			height: 24px;
			pointer-events: none;
			background: linear-gradient(to bottom, transparent, var(--nv-elevated));
			opacity: 0;
			transition: opacity var(--nv-dur-fast) ease;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size][data-pse-more='true'] .nv-dlg-foot::before) {
			opacity: 1;
		}

		.pse-body {
			gap: 8px;
		}

		.pse-og-thumb,
		.pse-og-empty {
			width: 44px;
			height: 44px;
		}

		.pse-targets {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
		}

		.pse-target-link {
			justify-content: center;
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}

		.pse-foot[data-count='1'] {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.pse-foot[data-count='2'] {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.pse-foot :global(.nv-btn),
		.pse-invite-card :global(.nv-btn) {
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.pse-link-bar :global(.nv-btn) {
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-sm);
			font-size: var(--nv-text-control);
		}
	}

	@media (max-width: 420px) {
		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-share]) .nv-dlg-grab-wrap) {
			padding: 8px 0 4px;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-share]) .nv-dlg-head) {
			padding: 8px 16px 12px;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-share]) .nv-dlg-body) {
			padding: 12px 16px 12px;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-share]) .nv-dlg-foot) {
			padding: 8px 16px max(12px, env(safe-area-inset-bottom, 0px));
		}
	}

	@media (max-width: 360px) {
		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-share]) .nv-dlg-head) {
			padding-inline: 12px;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-share]) .nv-dlg-body) {
			padding-inline: 12px;
		}

		:global([data-nv-root] .nv-dlg-panel[data-size]:has([data-pse-share]) .nv-dlg-foot) {
			padding-inline: 12px;
		}
	}

	@container (max-width: 420px) {
		.pse-body[data-pse-share] {
			gap: 8px;
		}

		.pse-link-bar {
			padding: 4px 4px 4px 12px;
		}

		.pse-og-main {
			align-items: center;
			gap: 8px;
			padding: 8px 12px;
		}

		.pse-og-thumb,
		.pse-og-empty {
			width: 44px;
			height: 44px;
			min-height: 0;
			border-radius: var(--nv-r-sm);
		}

		.pse-og-copy {
			padding: 0;
			gap: 0;
		}

		.pse-og-edit-strip {
			min-height: 36px;
			padding: 0 12px;
		}

		.pse-vis-row,
		.pse-invite-card {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
			padding-top: 8px;
		}

		.pse-vis-row :global(.nv-seg) {
			width: 100%;
		}

		.pse-vis-row :global(.nv-seg-opt) {
			min-height: 40px;
			height: auto;
			font-size: var(--nv-text-control);
		}

		.pse-invite-card :global(.nv-btn) {
			width: 100%;
		}

		.pse-targets-sec {
			gap: 8px;
			padding-top: 8px;
		}

		.pse-targets {
			gap: 8px;
		}
	}

	@media (prefers-reduced-motion: no-preference) {
		.pse-copy-glyph {
			transform: scale(0.45);
			filter: blur(3px);
			transition:
				opacity var(--nv-dur-base) var(--nv-ease-out),
				transform var(--nv-dur-base) var(--nv-ease-out),
				filter var(--nv-dur-base) var(--nv-ease-out);
		}

		.pse-copy-glyph[data-shown='true'] {
			transform: scale(1);
			filter: blur(0);
		}
	}
</style>
