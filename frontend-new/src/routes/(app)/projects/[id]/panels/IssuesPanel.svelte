<script lang="ts">
	import { ArrowUpRight, RotateCcw, Wrench } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { BoardColumn, ProjectIssue } from '$lib/adapters/api';
	import { crewMember, dropIndex, localDay, overdue } from '$lib/projects/issues';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	export type IssuesPanelProps = {
		columns: BoardColumn[] | null;
		loading?: boolean;
		failed?: boolean;
		timeZone?: string;
		now?: Date;
		locale?: string;
		onMove: (number: number, columnId: string, index: number) => void;
		onRetryIssue?: (number: number) => void;
		onRetryLoad?: () => void;
		onAskKodaFix?: (issue: ProjectIssue) => void;
		class?: string;
	};

	let {
		columns,
		loading = false,
		failed = false,
		timeZone,
		now = new Date(),
		locale,
		onMove,
		onRetryIssue,
		onRetryLoad,
		onAskKodaFix,
		class: className = '',
	}: IssuesPanelProps = $props();

	let dragging = $state<number | null>(null);
	let overCol = $state<string | null>(null);
	let mobileFilter = $state<string>('all');
	let rootWidth = $state(0);

	const showMobileTabs = $derived(rootWidth > 0 && rootWidth <= 560);

	const activeLocale = $derived(locale ?? getLocale());
	const today = $derived(localDay(now, timeZone));

	const KIND_LABELS: Record<ProjectIssue['kind'], () => string> = {
		task: m.issues_kind_task,
		enhancement: m.issues_kind_enhancement,
		bug: m.issues_kind_bug,
	};

	const SEVERITY_LABELS: Record<ProjectIssue['severity'], () => string> = {
		low: m.issues_severity_low,
		medium: m.issues_severity_medium,
		high: m.issues_severity_high,
		critical: m.issues_severity_critical,
	};

	function columnHead(column: BoardColumn): { name: string; hint?: string } {
		if (column.fixed === 'backlog') return { name: m.board_backlog() };
		if (column.fixed === 'ready') return { name: m.board_ready(), hint: m.board_ready_hint() };
		if (column.fixed === 'done') return { name: m.board_done_column(), hint: m.board_done_hint() };
		if (column.fixed === 'closed') return { name: m.board_closed_column() };
		return { name: column.name };
	}

	function severityTone(sev: ProjectIssue['severity']): 'danger' | 'warn' | 'neutral' {
		if (sev === 'critical') return 'danger';
		if (sev === 'high') return 'warn';
		return 'neutral';
	}

	function formatDay(day: string): string {
		return new Date(`${day}T00:00:00`).toLocaleDateString(activeLocale, { day: 'numeric', month: 'short' });
	}

	function formatPoints(points: number): string {
		if (points === 1) {
			return activeLocale.startsWith('id') ? '1 poin' : '1 pt';
		}
		return m.board_points({ count: points });
	}

	function issueAction(issue: ProjectIssue): { label: string; isFix: boolean } {
		if (issue.crew_state === 'failed' || issue.kind === 'bug') {
			return { label: 'Ask Koda to fix', isFix: true };
		}
		if (issue.kind === 'enhancement') {
			return { label: 'Ask Koda to build', isFix: false };
		}
		return { label: 'Ask Koda to start', isFix: false };
	}

	type IssueStatusView = {
		text: string;
		tone: 'neutral' | 'accent' | 'warn' | 'danger';
		crew?: CrewId;
		mood?: 'idle' | 'thinking' | 'happy';
	};

	function issueStatus(issue: ProjectIssue, column: BoardColumn): IssueStatusView | null {
		const who = crewMember(issue.crew_agent);
		const crew = who.crew ?? undefined;
		if (column.fixed === 'done') {
			return issue.crew_state
				? { text: m.board_done_by({ name: who.name }), tone: 'accent', crew, mood: 'happy' }
				: null;
		}
		if (column.fixed === 'closed') return null;
		if (issue.crew_state === 'queued') {
			return { text: m.board_queued({ name: who.name }), tone: 'neutral', crew, mood: 'idle' };
		}
		if (issue.crew_state === 'working') {
			const text = issue.assigned_by_agent
				? m.board_working_from({ name: who.name, from: crewMember(issue.assigned_by_agent).name })
				: m.board_working({ name: who.name });
			return { text, tone: 'accent', crew, mood: 'thinking' };
		}
		if (issue.crew_state === 'done') {
			return { text: m.board_done({ name: who.name }), tone: 'accent', crew, mood: 'happy' };
		}
		if (issue.crew_state === 'failed') {
			return { text: m.board_failed({ name: who.name }), tone: 'danger', crew, mood: 'idle' };
		}
		if (issue.due_on) {
			return overdue(issue.due_on, today)
				? { text: m.board_overdue({ date: formatDay(issue.due_on) }), tone: 'warn' }
				: { text: m.board_due({ date: formatDay(issue.due_on) }), tone: 'neutral' };
		}
		return null;
	}

	const normalizedColumns = $derived(
		(columns ?? []).map((col) => ({
			...col,
			head: columnHead(col),
		})),
	);

	const totalIssues = $derived(
		normalizedColumns.reduce((sum, col) => sum + col.issues.length, 0),
	);

	const moveOptions = $derived(
		normalizedColumns.map((col) => ({ value: col.id, label: col.head.name })),
	);

	const visibleMobileColumns = $derived(
		mobileFilter === 'all'
			? normalizedColumns
			: normalizedColumns.filter((col) => col.id === mobileFilter),
	);

	function handleDrop(event: DragEvent, column: BoardColumn) {
		event.preventDefault();
		const num = dragging;
		dragging = null;
		overCol = null;
		if (num === null) return;
		const cards = [...(event.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[data-card]')]
			.filter((card) => card.dataset.card !== String(num))
			.map((card) => {
				const rect = card.getBoundingClientRect();
				return { top: rect.top, height: rect.height };
			});
		onMove(num, column.id, dropIndex(cards, event.clientY));
	}

	function moveViaSelect(issueNumber: number, currentColId: string, targetColId: string) {
		if (targetColId === currentColId) return;
		const targetCol = normalizedColumns.find((col) => col.id === targetColId);
		onMove(issueNumber, targetColId, targetCol?.issues.length ?? 0);
	}

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}
</script>

<section bind:clientWidth={rootWidth} class={`ip-root ${className}`.trim()} aria-label={m.workspace_issues()}>
	{#if failed}
		<StateBanner
			kind="error"
			title={m.issues_failed_title()}
			detail={m.issues_failed_body()}
			actionLabel={onRetryLoad ? m.issues_retry_load() : undefined}
			onAction={onRetryLoad}
		/>
	{:else if loading || !columns}
		<div class="ip-loading" role="status" aria-label={m.issues_loading()}>
			<Skeleton shape="card" height="120px" />
			<Skeleton shape="card" height="120px" />
		</div>
	{:else if totalIssues === 0}
		<StateBanner
			kind="empty"
			title={m.issues_none_title()}
			detail={m.issues_none_body()}
		/>
	{:else}
		{#if showMobileTabs}
			<div class="ip-mobile-tabs" role="tablist" aria-label={m.issues_board_label()}>
				<button
					type="button"
					role="tab"
					aria-selected={mobileFilter === 'all'}
					class="ip-tab"
					data-active={mobileFilter === 'all' ? 'true' : undefined}
					onclick={() => (mobileFilter = 'all')}
				>
					<span>All</span>
					<span class="ip-tab-count">{totalIssues}</span>
				</button>
				{#each normalizedColumns as col (col.id)}
					<button
						type="button"
						role="tab"
						aria-selected={mobileFilter === col.id}
						class="ip-tab"
						data-active={mobileFilter === col.id ? 'true' : undefined}
						onclick={() => (mobileFilter = col.id)}
					>
						<span>{col.head.name}</span>
						<span class="ip-tab-count">{col.issues.length}</span>
					</button>
				{/each}
			</div>
		{/if}

		<div
			class="ip-board"
			data-nv-scroll=""
			role="region"
			aria-label={m.issues_board_label()}
			use:keyboardScroll
		>
			{#each visibleMobileColumns as col (col.id)}
				<section
					class="ip-col"
					aria-label={col.head.name}
					data-column={col.id}
					data-over={overCol === col.id ? 'true' : undefined}
					ondragover={(event) => {
						if (dragging === null) return;
						event.preventDefault();
						overCol = col.id;
					}}
					ondragleave={(event) => {
						if (!(event.currentTarget as HTMLElement).contains(event.relatedTarget as Node)) {
							if (overCol === col.id) overCol = null;
						}
					}}
					ondrop={(event) => handleDrop(event, col)}
				>
					<header class="ip-col-head">
						<h3 class="ip-col-title">{col.head.name}</h3>
						<Badge tone="neutral">{col.issues.length}</Badge>
					</header>
					{#if col.head.hint}
						<p class="ip-col-hint">{col.head.hint}</p>
					{/if}

					{#if col.issues.length > 0}
						<ul class="ip-card-list">
							{#each col.issues as issue (issue.number)}
								{@const status = issueStatus(issue, col)}
								{@const action = issueAction(issue)}
								{@const showRetry = Boolean(issue.crew_state === 'failed' && col.fixed === 'ready' && onRetryIssue)}
								{@const actionCount = (showRetry ? 1 : 0) + (onAskKodaFix ? 1 : 0)}
								<li
									class="ip-card"
									data-card={issue.number}
									data-dragging={dragging === issue.number ? 'true' : undefined}
									draggable="true"
									ondragstart={(event) => {
										dragging = issue.number;
										event.dataTransfer?.setData('text/plain', `#${issue.number}`);
									}}
									ondragend={() => {
										dragging = null;
										overCol = null;
									}}
								>
									<div class="ip-card-body">
										<div class="ip-card-top">
											<span class="ip-issue-num">#{issue.number}</span>
											<div class="ip-badges">
												<Badge tone="neutral">{KIND_LABELS[issue.kind]?.() ?? issue.kind}</Badge>
												<Badge tone={severityTone(issue.severity)}>{SEVERITY_LABELS[issue.severity]?.() ?? issue.severity}</Badge>
												{#if issue.points}
													<Badge tone="neutral">{formatPoints(issue.points)}</Badge>
												{/if}
											</div>
										</div>
										<p class="ip-issue-title">{issue.title}</p>

										{#if status}
											<div class="ip-status-row" data-tone={status.tone}>
												{#if status.crew}
													<Mascot agent={status.crew} size={20} live mood={status.mood ?? 'idle'} />
												{/if}
												<span class="ip-status-text">{status.text}</span>
											</div>
										{/if}

										<div class="ip-move-row">
											<Select
												label={m.board_move_label({ number: issue.number })}
												options={moveOptions}
												value={col.id}
												onchange={(target) => moveViaSelect(issue.number, col.id, target)}
											/>
										</div>

										{#if issue.session_id}
											<a
												href={`/chat/${encodeURIComponent(issue.session_id)}`}
												class="ip-chat-link"
											>
												<span>{m.board_open_chat()}</span>
												<Icon icon={ArrowUpRight} size={13} />
											</a>
										{/if}
									</div>

									{#if actionCount > 0}
										<div class="ip-card-foot" data-count={actionCount}>
											{#if showRetry && onRetryIssue}
												<Button variant="secondary" size="sm" onclick={() => onRetryIssue(issue.number)}>
													<Icon icon={RotateCcw} size={12} />
													<span>{m.board_retry()}</span>
												</Button>
											{/if}
											{#if onAskKodaFix}
												<Button variant="secondary" size="sm" onclick={() => onAskKodaFix(issue)}>
													<Icon icon={action.isFix ? Wrench : ArrowUpRight} size={12} />
													<span>{action.label}</span>
												</Button>
											{/if}
										</div>
									{/if}
								</li>
							{/each}
						</ul>
					{:else}
						<p class="ip-col-empty">{m.board_empty_column()}</p>
					{/if}
				</section>
			{/each}
		</div>
	{/if}
</section>

<style>
	.ip-root {
		container: ip-board / inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 14px;
		color: var(--nv-text);
	}

	.ip-loading {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}

	.ip-mobile-tabs {
		display: none;
		flex-wrap: wrap;
		gap: 6px;
		padding-bottom: 4px;
	}

	.ip-tab {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 36px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		font-weight: 500;
		white-space: nowrap;
		flex-shrink: 0;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ip-tab[data-active='true'] {
		background: var(--nv-accent-soft);
		border-color: var(--nv-accent);
		color: var(--nv-text);
		font-weight: 600;
	}

	.ip-tab-count {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ip-tab[data-active='true'] .ip-tab-count {
		color: var(--nv-text-2);
	}

	.ip-board {
		display: flex;
		width: 100%;
		align-items: flex-start;
		gap: 12px;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		padding-bottom: 6px;
	}

	.ip-col {
		display: flex;
		width: 280px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 10px;
		padding: 12px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ip-col[data-over='true'] {
		background: var(--nv-accent-soft);
		border-color: var(--nv-accent);
	}

	.ip-col-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.ip-col-title {
		margin: 0;
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--nv-text-3);
	}

	.ip-col-hint {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.ip-card-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.ip-card {
		container: ip-card / inline-size;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		cursor: grab;
	}

	.ip-card:active {
		cursor: grabbing;
	}

	.ip-card[data-dragging='true'] {
		opacity: 0.5;
	}

	.ip-card-body {
		display: flex;
		flex-direction: column;
		gap: 9px;
		padding: 12px;
	}

	.ip-card-top {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
	}

	.ip-issue-num {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ip-badges {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.ip-issue-title {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		line-height: 1.4;
		color: var(--nv-text);
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.ip-status-row {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ip-status-row[data-tone='danger'] {
		color: var(--nv-danger);
	}

	.ip-status-row[data-tone='warn'] {
		color: var(--nv-warn);
	}

	.ip-status-row[data-tone='accent'] {
		color: var(--nv-accent-text);
	}

	.ip-status-text {
		min-width: 0;
		flex: 1;
	}

	.ip-move-row {
		width: 100%;
		min-width: 0;
	}

	.ip-chat-link {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		align-self: flex-start;
		min-height: 30px;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		color: var(--nv-accent-text);
		text-decoration: none;
	}

	.ip-card-foot {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding: 9px 12px;
		border-top: 1px solid var(--nv-border);
		background: transparent;
	}

	.ip-col-empty {
		margin: 0;
		padding: 18px 12px;
		border-radius: var(--nv-r-md);
		border: 1px dashed var(--nv-border-strong);
		text-align: center;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	@media (hover: hover) and (pointer: fine) {
		.ip-chat-link:hover {
			text-decoration: underline;
		}
	}

	@container ip-board (min-width: 561px) and (max-width: 1040px) {
		.ip-board {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			align-items: stretch;
			overflow-x: visible;
		}

		.ip-col {
			width: auto;
			min-width: 0;
		}
	}

	@container ip-board (max-width: 560px) {
		.ip-mobile-tabs {
			display: flex;
		}

		.ip-board {
			display: flex;
			flex-direction: column;
			overflow-x: visible;
		}

		.ip-col {
			width: 100%;
		}

		.ip-loading {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 639px) {
		.ip-mobile-tabs {
			display: flex;
		}

		.ip-board {
			display: flex;
			flex-direction: column;
			overflow-x: visible;
		}

		.ip-col {
			width: 100%;
		}

		.ip-loading {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@container ip-board (max-width: 440px) {
		.ip-tab {
			min-height: 44px;
			padding: 0 10px;
		}

		.ip-chat-link {
			min-height: 44px;
		}
	}

	@container ip-card (max-width: 440px) {
		.ip-card-foot[data-count='1'] {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.ip-card-foot[data-count='2'] {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.ip-card-foot :global(.nv-btn) {
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}

	@container ip-card (max-width: 340px) {
		.ip-card-foot[data-count='1'],
		.ip-card-foot[data-count='2'] {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			grid-auto-flow: row;
		}

		.ip-card-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			height: auto;
			white-space: normal;
			text-align: center;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
