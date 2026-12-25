<script lang="ts" module>
	export type QueueAuthorTone = 'teal' | 'orange' | 'violet' | 'blue' | 'plain';

	export type TurnQueueAsk = {
		id: string;
		text: string;
		who: {
			name: string;
			initials: string;
			tone?: QueueAuthorTone;
		};
		state: 'running' | 'next' | 'queued';
		meta?: string;
		elapsed?: string;
	};

	export type TurnPublishRequest = {
		id: string;
		requestedByName: string;
		meta: string;
		note?: string | null;
		filesCount?: number | null;
		askSummary?: string | null;
		environment?: string;
		status: 'pending' | 'approved' | 'declined' | 'cancelled';
		decidedAt?: string;
	};

	export type AskBuiltSummary = {
		authorName?: string;
		filesCount: number;
		testsPassed?: boolean | null;
		summary?: string;
	};
</script>

<script lang="ts">
	import { CheckCircle2, ChevronUp, Hourglass, Rocket, Users, X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import ApprovalCard, { type ApprovalField } from '$lib/ui/blocks/ApprovalCard.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	type Props = {
		asks?: TurnQueueAsk[];
		movableIndex?: number;
		minQueueVisible?: number;
		removingId?: string | null;
		reorderingId?: string | null;
		role?: 'admin' | 'member' | 'viewer' | null;
		requests?: TurnPublishRequest[];
		myRequest?: TurnPublishRequest | null;
		canAskPublish?: boolean;
		askingPublish?: boolean;
		answeringId?: string | null;
		askBuilt?: AskBuiltSummary | null;
		collapsibleMobile?: boolean;
		showEmptyRequests?: boolean;
		onFirst?: (index: number) => void;
		onRemove?: (index: number) => void;
		onNow?: (index: number) => void;
		onApprove?: (requestId: string) => void;
		onDecline?: (requestId: string) => void;
		onReview?: () => void;
		onAskPublish?: () => void;
		onCancelRequest?: (requestId: string) => void;
		class?: string;
	};

	let {
		asks = [],
		movableIndex = -1,
		minQueueVisible = 2,
		removingId = null,
		reorderingId = null,
		role = null,
		requests = [],
		myRequest = null,
		canAskPublish = false,
		askingPublish = false,
		answeringId = null,
		askBuilt = null,
		collapsibleMobile = false,
		showEmptyRequests = false,
		onFirst,
		onRemove,
		onNow,
		onApprove,
		onDecline,
		onReview,
		onAskPublish,
		onCancelRequest,
		class: className = '',
	}: Props = $props();

	let myRequestOpen = $state(false);
	let queueSheetOpen = $state(false);

	const showQueue = $derived(asks.length >= minQueueVisible);
	const queueTitle = $derived(
		asks.length === 1 ? m.queue_title_one() : m.queue_title({ count: String(asks.length) }),
	);
	const movableAsk = $derived(
		movableIndex >= 0 && movableIndex < asks.length ? asks[movableIndex] : null,
	);
	const runningAsk = $derived(asks.find((item) => item.state === 'running') ?? null);
	const showMemberBar = $derived(role === 'member' && (Boolean(myRequest) || (canAskPublish && Boolean(onAskPublish))));
	const hasContent = $derived(
		Boolean(askBuilt) || requests.length > 0 || showEmptyRequests || showMemberBar || showQueue,
	);

	function firstName(full: string): string {
		return full.trim().split(/\s+/)[0] || full;
	}

	function mapRequestStatus(status: TurnPublishRequest['status']): 'pending' | 'approved' | 'rejected' | 'cancelled' {
		if (status === 'declined') return 'rejected';
		return status;
	}

	function fieldsFor(row: TurnPublishRequest): ApprovalField[] {
		const out: ApprovalField[] = [{ key: 'Requested by', value: row.requestedByName }];
		if (row.filesCount !== undefined && row.filesCount !== null) {
			out.push({
				key: 'Changed files',
				value:
					row.filesCount === 1
						? m.publish_request_files_one()
						: m.publish_request_files({ count: row.filesCount }),
			});
		}
		if (row.askSummary) {
			out.push({ key: 'Ask', value: row.askSummary });
		}
		if (row.note) {
			out.push({ key: 'Note', value: row.note });
		}
		if (row.environment) {
			out.push({ key: 'Environment', value: row.environment });
		}
		return out;
	}

	const builtFilesText = $derived(
		askBuilt
			? askBuilt.filesCount === 1
				? m.publish_request_files_one()
				: m.publish_request_files({ count: askBuilt.filesCount })
			: '',
	);
</script>

{#if hasContent}
	<div class={`tqt-root ${className}`.trim()}>
		{#if askBuilt}
			<div class="tqt-built" role="status">
				<span class="tqt-built-lead">
					<Mascot agent="koda" size={16} live mood="happy" />
					<span class="tqt-built-text">
						{askBuilt.summary ??
							(askBuilt.authorName
								? `${firstName(askBuilt.authorName)}’s ask built in the preview`
								: 'Built in the preview')}
					</span>
				</span>
				<span class="tqt-built-meta">
					<Badge tone="neutral">{builtFilesText}</Badge>
					{#if askBuilt.testsPassed === true}
						<Badge tone="accent">
							<Icon icon={CheckCircle2} size={12} />
							<span>tests pass</span>
						</Badge>
					{:else if askBuilt.testsPassed === false}
						<Badge tone="warn">tests need attention</Badge>
					{/if}
				</span>
			</div>
		{/if}

		{#if requests.length > 0}
			<div class="tqt-requests">
				{#each requests as row (row.id)}
					{@const personFirst = firstName(row.requestedByName)}
					<ApprovalCard
						agent="koda"
						title={m.publish_request_title({ name: personFirst })}
						subtitle={row.meta?.trim() || undefined}
						status={mapRequestStatus(row.status)}
						decidedAt={row.decidedAt}
						fields={fieldsFor(row)}
						busy={answeringId === row.id}
						approveLabel={m.ws_publish()}
						denyLabel={m.publish_request_decline()}
						denyAriaLabel={m.publish_request_decline_of({ name: row.requestedByName })}
						reviewLabel={m.publish_review()}
						onApprove={() => onApprove?.(row.id)}
						onDeny={() => onDecline?.(row.id)}
						onReview={onReview}
					/>
				{/each}
			</div>
		{:else if showEmptyRequests}
			<StateBanner
				kind="empty"
				title="No publish requests waiting"
				detail="Teammates without publish access can ask an admin here."
			/>
		{/if}

		{#if showMemberBar}
			<div class="tqt-member-bar">
				{#if myRequest}
					<button
						type="button"
						class="tqt-member-btn"
						data-pending="true"
						aria-haspopup="dialog"
						onclick={() => (myRequestOpen = true)}
					>
						<Icon icon={Hourglass} size={14} />
						<span>{m.publish_asked()}</span>
					</button>
				{:else if canAskPublish && onAskPublish}
					<Button
						variant="primary"
						size="sm"
						loading={askingPublish}
						class="tqt-ask-btn"
						onclick={onAskPublish}
					>
						<Icon icon={Rocket} size={14} />
						<span>{m.publish_ask()}</span>
					</Button>
				{/if}
			</div>
		{/if}

		{#if showQueue}
			{#if collapsibleMobile}
				<button
					type="button"
					class="tqt-mobile-pill"
					aria-haspopup="dialog"
					onclick={() => (queueSheetOpen = true)}
				>
					<Mascot agent="koda" size={16} live mood="thinking" />
					<span class="tqt-mobile-pill-text">
						{queueTitle}{#if runningAsk} · {firstName(runningAsk.who.name)} running{/if}
					</span>
					{#if runningAsk?.elapsed}
						<span class="tqt-elapsed">{runningAsk.elapsed}</span>
					{/if}
					<Icon icon={ChevronUp} size={14} />
				</button>
			{/if}

			<section
				aria-label={queueTitle}
				class="tqt-queue"
				data-collapsible-mobile={collapsibleMobile ? 'true' : undefined}
			>
				<header class="tqt-q-head">
					<span class="tqt-q-title-wrap">
						<Mascot agent="koda" size={20} live mood="thinking" />
						<span class="tqt-q-title">{queueTitle}</span>
					</span>
					<span class="tqt-q-meta">{m.queue_meta()}</span>
				</header>

				<ol class="tqt-q-list">
					{#each asks as ask, index (ask.id)}
						<li class="tqt-q-row" data-state={ask.state}>
							<span class="tqt-q-pos">{index + 1}</span>
							<span class="tqt-avatar" data-tone={ask.who.tone ?? 'plain'} aria-hidden="true">
								{ask.who.initials}
							</span>
							<div class="tqt-q-copy">
								<span class="tqt-q-text">{ask.text}</span>
								<span class="tqt-q-sub">
									{#if ask.meta}
										<span>{ask.meta}</span>
									{/if}
									{#if ask.elapsed}
										<span class="tqt-elapsed">{ask.elapsed}</span>
									{/if}
								</span>
							</div>
							<div class="tqt-q-end">
								{#if ask.state === 'running'}
									<Badge tone="accent" dot>{m.build_working({ name: 'Koda' })}</Badge>
								{:else}
									{#if ask.state === 'next'}
										<Badge tone="neutral">{m.queue_next()}</Badge>
									{/if}
									{#if onNow}
										<Button variant="ghost" size="sm" onclick={() => onNow(index)}><span>{m.queue_now()}</span></Button>
									{/if}
									{#if onRemove}
										<button
											type="button"
											class="tqt-remove"
											aria-label={m.queue_remove()}
											disabled={removingId === ask.id}
											aria-busy={removingId === ask.id ? 'true' : undefined}
											onclick={() => onRemove(index)}
										>
											<Icon icon={X} size={14} />
										</button>
									{/if}
								{/if}
							</div>
						</li>
					{/each}
				</ol>

				{#if !onNow}<footer class="tqt-q-foot">
					<span class="tqt-q-hint">{m.queue_hint({ agent: 'Koda' })}</span>
					{#if onFirst && movableAsk && movableIndex >= 0}
						<Button
							variant="secondary"
							size="sm"
							loading={reorderingId === movableAsk.id}
							class="tqt-first-btn"
							onclick={() => onFirst(movableIndex)}
						>
							<Icon icon={Users} size={13} />
							<span>{m.queue_first({ name: firstName(movableAsk.who.name) })}</span>
						</Button>
					{/if}
				</footer>{/if}
			</section>
		{/if}
	</div>
{/if}

<Dialog
	bind:open={myRequestOpen}
	title={m.publish_request_mine_title()}
	subtitle={m.publish_request_mine_body()}
	size="sm"
>
	{#if myRequest}
		<p class="tqt-mine-meta">{myRequest.meta}</p>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="sm" onclick={() => (myRequestOpen = false)}>
			<span>{m.publish_request_keep()}</span>
		</Button>
		<Button
			variant="danger"
			size="sm"
			loading={Boolean(myRequest && answeringId === myRequest.id)}
			onclick={() => {
				if (!myRequest) return;
				onCancelRequest?.(myRequest.id);
				myRequestOpen = false;
			}}
		>
			<span>{m.publish_request_cancel()}</span>
		</Button>
	{/snippet}
</Dialog>

{#if collapsibleMobile && showQueue}
	<Dialog bind:open={queueSheetOpen} title={queueTitle} subtitle={m.queue_meta()} size="md">
		<ol class="tqt-sheet-list">
			{#each asks as ask, index (ask.id)}
				<li class="tqt-q-row" data-state={ask.state}>
					<span class="tqt-q-pos">{index + 1}</span>
					<span class="tqt-avatar" data-tone={ask.who.tone ?? 'plain'} aria-hidden="true">
						{ask.who.initials}
					</span>
					<div class="tqt-q-copy">
						<span class="tqt-q-text">{ask.text}</span>
						<span class="tqt-q-sub">
							{#if ask.meta}<span>{ask.meta}</span>{/if}
							{#if ask.elapsed}<span class="tqt-elapsed">{ask.elapsed}</span>{/if}
						</span>
					</div>
					<div class="tqt-q-end">
						{#if ask.state === 'running'}
							<Badge tone="accent" dot>{m.build_working({ name: 'Koda' })}</Badge>
						{:else if onRemove}
							<button
								type="button"
								class="tqt-remove"
								aria-label={m.queue_remove()}
								disabled={removingId === ask.id}
								onclick={() => onRemove(index)}
							>
								<Icon icon={X} size={14} />
							</button>
						{/if}
					</div>
				</li>
			{/each}
		</ol>
		{#snippet footer()}
			{#if onFirst && movableAsk && movableIndex >= 0}
				<Button
					variant="primary"
					size="sm"
					width="full"
					loading={reorderingId === movableAsk.id}
					onclick={() => {
						onFirst(movableIndex);
						queueSheetOpen = false;
					}}
				>
					<Icon icon={Users} size={13} />
					<span>{m.queue_first({ name: firstName(movableAsk.who.name) })}</span>
				</Button>
			{/if}
		{/snippet}
	</Dialog>
{/if}

<style>
	.tqt-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 10px;
	}

	.tqt-built {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 9px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.tqt-built-lead {
		display: inline-flex;
		min-width: 0;
		flex: 1 1 180px;
		align-items: center;
		gap: 8px;
	}

	.tqt-built-text {
		min-width: 0;
		font-size: var(--nv-text-control);
		font-weight: 500;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.tqt-built-meta {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.tqt-requests {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 100%;
		min-width: 0;
	}

	.tqt-requests :global(.ap-sub-row) {
		column-gap: 8px;
		row-gap: 2px;
	}

	.tqt-requests :global(.ap-sep) {
		display: none;
	}

	.tqt-member-bar {
		display: flex;
		align-items: center;
		justify-content: flex-end;
	}

	.tqt-member-btn {
		display: inline-flex;
		min-height: 34px;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: 600;
		box-shadow: var(--nv-specular);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.tqt-member-btn:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.tqt-member-btn:hover {
			background: var(--nv-surface-hover);
		}
	}

	.tqt-mobile-pill {
		display: none;
	}

	.tqt-queue {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.tqt-q-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 10px 14px;
		background: var(--nv-rail);
	}

	.tqt-q-title-wrap {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.tqt-q-title {
		font-size: var(--nv-text-control);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.tqt-q-meta {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.tqt-q-list,
	.tqt-sheet-list {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.tqt-q-row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		min-width: 0;
	}

	.tqt-q-pos {
		width: 14px;
		flex-shrink: 0;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.tqt-avatar {
		display: inline-flex;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 600;
		letter-spacing: -0.04em;
	}

	.tqt-avatar[data-tone='teal'] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.tqt-avatar[data-tone='orange'] {
		border-color: color-mix(in oklab, var(--nv-warn) 45%, transparent);
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.tqt-avatar[data-tone='violet'] {
		border-color: color-mix(in oklab, var(--nv-violet) 45%, transparent);
		background: var(--nv-violet-soft);
		color: var(--nv-violet);
	}

	.tqt-avatar[data-tone='blue'] {
		border-color: color-mix(in oklab, var(--nv-info) 45%, transparent);
		background: var(--nv-info-soft);
		color: var(--nv-info);
	}

	.tqt-q-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.tqt-q-text {
		font-size: var(--nv-text-body);
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.tqt-q-sub {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.tqt-elapsed {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-accent-text);
	}

	.tqt-q-end {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 6px;
	}

	.tqt-remove {
		display: inline-flex;
		width: 30px;
		height: 30px;
		align-items: center;
		justify-content: center;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.tqt-remove:active {
		transform: scale(0.95);
	}

	@media (hover: hover) and (pointer: fine) {
		.tqt-remove:hover {
			background: var(--nv-danger-soft);
			color: var(--nv-danger);
		}
	}

	.tqt-q-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.tqt-q-hint {
		min-width: 0;
		flex: 1;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.tqt-mine-meta {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	@container (max-width: 440px) {
		.tqt-member-btn,
		.tqt-member-bar :global(.tqt-ask-btn) {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.tqt-queue[data-collapsible-mobile='true'] {
			display: none;
		}

		.tqt-mobile-pill {
			display: flex;
			width: 100%;
			min-height: 44px;
			align-items: center;
			gap: 8px;
			padding: 0 12px;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
			color: var(--nv-text);
			font-size: var(--nv-text-control);
			font-weight: 600;
			cursor: pointer;
			touch-action: manipulation;
		}

		.tqt-mobile-pill-text {
			min-width: 0;
			flex: 1;
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
			text-align: start;
		}

		.tqt-q-row {
			flex-wrap: wrap;
			padding: 10px 12px;
		}

		.tqt-remove {
			width: 44px;
			height: 44px;
			border-radius: var(--nv-r-md);
			border-color: var(--nv-border);
			background: var(--nv-bg);
		}

		.tqt-q-foot {
			flex-direction: column;
			align-items: stretch;
			padding: 10px 12px;
		}

		.tqt-q-foot :global(.tqt-first-btn) {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}

	@container (max-width: 380px) {
		.tqt-built {
			flex-direction: column;
			align-items: flex-start;
		}

		.tqt-built-lead {
			width: 100%;
			flex: 0 0 auto;
		}

		.tqt-q-row {
			display: grid;
			grid-template-columns: auto auto minmax(0, 1fr);
			grid-template-areas:
				'pos avatar end'
				'copy copy copy';
			align-items: center;
			row-gap: 8px;
			column-gap: 8px;
		}

		.tqt-q-pos {
			grid-area: pos;
		}

		.tqt-avatar {
			grid-area: avatar;
		}

		.tqt-q-end {
			grid-area: end;
			justify-self: end;
		}

		.tqt-q-copy {
			grid-area: copy;
			width: 100%;
		}
	}

	@container (max-width: 360px) {
		.tqt-member-bar {
			width: 100%;
			justify-content: stretch;
		}

		.tqt-member-btn,
		.tqt-member-bar :global(.tqt-ask-btn) {
			width: 100%;
			min-width: 0;
			min-height: 44px;
		}
	}
</style>
