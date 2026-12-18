<script lang="ts">
	import {
		AlertTriangle,
		Check,
		ChevronDown,
		ChevronUp,
		Copy,
		ExternalLink,
		Square,
		Wrench,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { DeployRowData } from '$lib/projects/deploy';
	import type { FailedPublish } from '../phone';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import OpsPanel, { type OpsDeployment } from '$lib/ui/blocks/OpsPanel.svelte';
	import ProgressBlock from '$lib/ui/blocks/ProgressBlock.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { sanitizeUiError } from './plainError';

	export type RunningPublishInfo = {
		id: string;
		version: number;
		elapsed: string;
	};

	export type DeploymentsPanelProps = {
		available: boolean;
		liveUrl?: string | null;
		shownUrl?: string | null;
		rows: DeployRowData[];
		nextNumber: number;
		role?: string | null;
		loading?: boolean;
		error?: string | null;
		running?: RunningPublishInfo | null;
		cancelling?: boolean;
		failure?: FailedPublish | null;
		rollingBackId?: string | null;
		onPublish?: () => void;
		onStopPublish?: (publishId: string) => void;
		onRollback?: (publishId: string) => void;
		onFixFailure?: (failure: FailedPublish) => void;
		onViewLog?: (failure: FailedPublish) => void;
		onRetry?: () => void;
		class?: string;
	};

	let {
		available,
		liveUrl = null,
		shownUrl = null,
		rows,
		nextNumber,
		role = 'admin',
		loading = false,
		error = null,
		running = null,
		cancelling = false,
		failure = null,
		rollingBackId = null,
		onPublish,
		onStopPublish,
		onRollback,
		onFixFailure,
		onViewLog,
		onRetry,
		class: className = '',
	}: DeploymentsPanelProps = $props();

	let logExpanded = $state(false);
	let copiedUrl = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	const canAdmin = $derived(!role || role === 'admin');
	const settledRows = $derived(rows.filter((row) => row.state !== 'running'));
	const displayUrl = $derived(shownUrl ?? (liveUrl ? liveUrl.replace(/^https?:\/\//, '').replace(/\/$/, '') : null));

	const opsDeployments = $derived<OpsDeployment[]>(
		settledRows.map((row) => {
			const cleanErr = row.error ? sanitizeUiError(row.error, m.deploy_failed_body()) : null;
			const meta = cleanErr && row.state === 'failed' ? `${row.meta} · ${cleanErr}` : row.meta;
			const status: OpsDeployment['status'] =
				row.state === 'live'
					? 'live'
					: row.state === 'failed'
						? 'failed'
						: 'previous';
			return {
				id: row.id,
				version: row.number,
				title: row.title,
				meta,
				status,
			};
		}),
	);

	function handleOpsRollback(versionLabel: string) {
		if (!canAdmin || !onRollback || rollingBackId) return;
		const matched = settledRows.find((row) => row.number === versionLabel && row.state === 'rollback');
		if (matched) onRollback(matched.id);
	}

	async function copyLiveUrl() {
		if (!liveUrl) return;
		try {
			await navigator.clipboard.writeText(liveUrl);
			copiedUrl = true;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				copiedUrl = false;
			}, 1600);
		} catch {
			copiedUrl = false;
		}
	}

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}
</script>

<section class={`dp-root ${className}`.trim()} aria-label={m.workspace_deployments()}>
	{#if !available}
		<StateBanner
			kind="empty"
			title={m.deploy_unavailable_title()}
			detail={m.deploy_unavailable_body()}
		/>
	{:else if loading}
		<OpsPanel kind="deployments" state="loading" />
	{:else if error}
		<OpsPanel
			kind="deployments"
			state="error"
			errorTitle={m.deploy_couldnt_start()}
			errorDetail={sanitizeUiError(error, m.action_failed())}
			retryLabel={m.action_retry()}
			onRetry={onRetry}
		/>
	{:else}
		{#if liveUrl && displayUrl}
			<div class="dp-live-bar">
				<div class="dp-live-copy">
					<Badge tone="accent" dot>{m.deploy_state_live()}</Badge>
					<span class="dp-live-url">{m.deploy_live_at({ address: displayUrl })}</span>
				</div>
				<div class="dp-live-actions">
					<button
						type="button"
						class="dp-copy-btn"
						data-copied={copiedUrl ? 'true' : undefined}
						aria-label={copiedUrl ? m.copy_done() : m.build_copy_link()}
						onclick={() => void copyLiveUrl()}
					>
						<span class="dp-copy-stack" aria-hidden="true">
							<span class="dp-copy-glyph" data-shown={!copiedUrl ? 'true' : undefined}>
								<Icon icon={Copy} size={14} />
							</span>
							<span class="dp-copy-glyph" data-shown={copiedUrl ? 'true' : undefined}>
								<Icon icon={Check} size={14} />
							</span>
						</span>
					</button>
					<Button variant="secondary" size="sm" href={liveUrl} target="_blank" ariaLabel={m.workspace_open_tab()}>
						<Icon icon={ExternalLink} size={13} />
					</Button>
				</div>
			</div>
		{/if}

		{#if running}
			<div class="dp-running-card">
				<ProgressBlock
					kind="task"
					agent="koda"
					title={m.deploy_number({ number: running.version })}
					detail={m.projects_deploy_sheet_time()}
					status="running"
					statusLabel={m.deploy_state_running()}
					eta={running.elapsed || undefined}
				/>
				{#if canAdmin && onStopPublish}
					<div class="dp-card-foot" data-count="1">
						<Button
							variant="danger"
							size="sm"
							loading={cancelling}
							onclick={() => onStopPublish(running.id)}
						>
							<Icon icon={Square} size={12} />
							<span>Stop publish</span>
						</Button>
					</div>
				{/if}
			</div>
		{/if}

		{#if failure}
			{@const failMsg = sanitizeUiError(failure.message, m.deploy_failed_body())}
			{@const failMeta = [
				failure.number > 0 ? m.projects_deploy({ number: failure.number }) : null,
				m.pb_failed_step({ step: failure.step }),
				failure.elapsed,
			]
				.filter(Boolean)
				.join(' · ')}
			{@const failActionCount = (onViewLog || failure.tail.length > 0 ? 1 : 0) + (onFixFailure ? 1 : 0)}
			<div class="dp-fail-card" role="alert">
				<div class="dp-fail-head">
					<div class="dp-fail-title-row">
						<span class="dp-fail-icon" aria-hidden="true">
							<Icon icon={AlertTriangle} size={15} />
						</span>
						<h3 class="dp-fail-title">{m.pb_build_failed()}</h3>
						<Badge tone="danger">{m.deploy_state_failed()}</Badge>
					</div>
					<p class="dp-fail-explain">
						{failure.live
							? m.pb_failed_said_live({ step: failure.step, number: failure.live })
							: m.pb_failed_first({ step: failure.step })}
					</p>
					<p class="dp-fail-msg">{failMsg}</p>
					{#if failMeta}
						<span class="dp-fail-meta">{failMeta}</span>
					{/if}
				</div>

				{#if failure.tail.length > 0 && logExpanded && !onViewLog}
					<div
						class="dp-log-wrap"
						data-nv-scroll=""
						role="log"
						aria-label={m.pb_log_title()}
						use:keyboardScroll
					>
						{#each failure.tail as line, idx (idx)}
							<div class="dp-log-line">{line}</div>
						{/each}
					</div>
				{/if}

				{#if failActionCount > 0}
					<div class="dp-card-foot" data-count={failActionCount}>
						{#if onViewLog}
							<Button variant="secondary" size="sm" onclick={() => onViewLog(failure)}>
								<span>{m.pb_view_log()}</span>
							</Button>
						{:else if failure.tail.length > 0}
							<Button variant="secondary" size="sm" onclick={() => (logExpanded = !logExpanded)}>
								<Icon icon={logExpanded ? ChevronUp : ChevronDown} size={13} />
								<span>{logExpanded ? 'Hide log' : m.pb_view_log()}</span>
							</Button>
						{/if}
						{#if onFixFailure}
							<Button variant="primary" size="sm" onclick={() => onFixFailure(failure)}>
								<Icon icon={Wrench} size={13} />
								<span>{m.pb_fix_it()}</span>
							</Button>
						{/if}
					</div>
				{/if}
			</div>
		{/if}

		{#if settledRows.length === 0 && !running}
			<OpsPanel
				kind="deployments"
				deployments={[]}
				emptyTitle={m.deploy_none_title()}
				emptyDetail={m.deploy_none_body()}
				emptyActionLabel={canAdmin && onPublish ? m.deploy_publish_as({ number: nextNumber }) : undefined}
				onEmptyAction={onPublish}
			/>
		{:else if settledRows.length > 0}
			<OpsPanel
				kind="deployments"
				deployments={opsDeployments}
				rollbackLabel="Rollback"
				onRollback={canAdmin && onRollback ? handleOpsRollback : undefined}
			/>
			<p class="dp-note">{m.deploy_rollback_note({ number: nextNumber })}</p>
		{/if}
	{/if}
</section>

<style>
	.dp-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 12px;
		color: var(--nv-text);
	}

	.dp-live-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 10px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.dp-live-copy {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-width: 0;
		flex: 1;
	}

	.dp-live-url {
		min-width: 0;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.dp-live-actions {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.dp-copy-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.dp-copy-btn[data-copied='true'] {
		border-color: var(--nv-accent);
		color: var(--nv-accent-text);
	}

	.dp-copy-btn:active {
		transform: scale(0.95);
	}

	.dp-copy-stack {
		display: grid;
		place-items: center;
	}

	.dp-copy-glyph {
		grid-area: 1 / 1;
		display: inline-flex;
		opacity: 0;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.dp-copy-glyph[data-shown='true'] {
		opacity: 1;
	}

	.dp-running-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.dp-fail-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-danger) 35%, transparent);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.dp-fail-head {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 14px;
	}

	.dp-fail-title-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.dp-fail-icon {
		display: inline-flex;
		color: var(--nv-danger);
	}

	.dp-fail-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		color: var(--nv-text);
		text-wrap: balance;
		flex: 1;
		min-width: 0;
	}

	.dp-fail-explain {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.dp-fail-msg {
		margin: 0;
		padding: 8px 10px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-danger-soft);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.dp-fail-meta {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.dp-log-wrap {
		max-height: 200px;
		overflow: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.dp-log-line {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.dp-card-foot {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
		border-radius: 0 0 var(--nv-r-lg) var(--nv-r-lg);
	}

	.dp-running-card .dp-card-foot {
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
	}

	.dp-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	@media (prefers-reduced-motion: no-preference) {
		.dp-copy-glyph {
			transform: scale(0.45);
			filter: blur(3px);
			transition:
				opacity var(--nv-dur-base) var(--nv-ease-out),
				transform var(--nv-dur-base) var(--nv-ease-out),
				filter var(--nv-dur-base) var(--nv-ease-out);
		}

		.dp-copy-glyph[data-shown='true'] {
			transform: scale(1);
			filter: blur(0);
		}
	}

	@media (hover: hover) and (pointer: fine) {
		.dp-copy-btn:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	@container (max-width: 440px) {
		.dp-copy-btn {
			width: 44px;
			height: 44px;
			border-radius: var(--nv-r-md);
		}

		.dp-live-actions :global(.nv-btn) {
			min-height: 44px;
			min-width: 44px;
			border-radius: var(--nv-r-md);
		}

		.dp-card-foot[data-count='1'] {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.dp-card-foot[data-count='2'] {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.dp-card-foot :global(.nv-btn) {
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
