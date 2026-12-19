<script lang="ts">
	import { CheckCircle2, RotateCcw, Send, Sparkles, Trash2, X } from '@lucide/svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import { groupCommentThreads, type CommentPinPayload, type CommentThread, type PreviewComment } from './previewToolbar';

	type Props = {
		comments: PreviewComment[];
		routePath: string;
		commentMode: boolean;
		loading?: boolean;
		error?: string | null;
		pendingPin: CommentPinPayload | null;
		selectedCommentId: string | null;
		onSelectComment: (id: string | null) => void;
		onPlacePin: (pin: CommentPinPayload) => void;
		onCancelPin: () => void;
		onCreateComment: (input: {
			parent_id?: string;
			route_path: string;
			selector?: string;
			design_id?: string;
			x_pct?: number;
			y_pct?: number;
			body: string;
		}) => Promise<boolean>;
		onToggleStatus: (commentId: string, status: 'open' | 'resolved') => Promise<void>;
		onDelete: (commentId: string) => Promise<void>;
		onSendToKoda: (thread: CommentThread) => void;
		onRetry: () => void;
	};

	let {
		comments,
		routePath,
		commentMode,
		loading = false,
		error = null,
		pendingPin,
		selectedCommentId,
		onSelectComment,
		onPlacePin,
		onCancelPin,
		onCreateComment,
		onToggleStatus,
		onDelete,
		onSendToKoda,
		onRetry,
	}: Props = $props();

	let showResolved = $state(false);
	let draftBody = $state('');
	let replyBody = $state('');
	let submitting = $state(false);
	let busyId = $state<string | null>(null);

	const allThreads = $derived(groupCommentThreads(comments, routePath));
	const visibleThreads = $derived(showResolved ? allThreads : allThreads.filter((t) => t.root.status === 'open'));
	const resolvedCount = $derived(allThreads.filter((t) => t.root.status === 'resolved').length);
	const activeThread = $derived(allThreads.find((t) => t.root.id === selectedCommentId) ?? null);

	function handleSurfaceClick(event: MouseEvent) {
		if (!commentMode) return;
		const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
		const xPct = Math.min(100, Math.max(0, Math.round(((event.clientX - rect.left) / Math.max(1, rect.width)) * 10000) / 100));
		const yPct = Math.min(100, Math.max(0, Math.round(((event.clientY - rect.top) / Math.max(1, rect.height)) * 10000) / 100));
		onSelectComment(null);
		onPlacePin({ routePath, xPct, yPct, selector: null, designId: null });
	}

	async function submitNewPin(event: SubmitEvent) {
		event.preventDefault();
		if (!pendingPin || !draftBody.trim() || submitting) return;
		submitting = true;
		const ok = await onCreateComment({
			route_path: pendingPin.routePath,
			selector: pendingPin.selector ?? undefined,
			design_id: pendingPin.designId ?? undefined,
			x_pct: pendingPin.xPct,
			y_pct: pendingPin.yPct,
			body: draftBody.trim(),
		});
		submitting = false;
		if (ok) {
			draftBody = '';
			onCancelPin();
		}
	}

	async function submitReply(event: SubmitEvent) {
		event.preventDefault();
		if (!activeThread || !replyBody.trim() || submitting) return;
		submitting = true;
		const ok = await onCreateComment({
			parent_id: activeThread.root.id,
			route_path: activeThread.root.route_path ?? routePath,
			body: replyBody.trim(),
		});
		submitting = false;
		if (ok) replyBody = '';
	}

	async function toggleResolved(thread: CommentThread) {
		if (busyId) return;
		busyId = thread.root.id;
		try {
			await onToggleStatus(thread.root.id, thread.root.status === 'open' ? 'resolved' : 'open');
		} finally {
			busyId = null;
		}
	}

	async function removeThread(thread: CommentThread) {
		if (busyId) return;
		busyId = thread.root.id;
		try {
			await onDelete(thread.root.id);
			onSelectComment(null);
		} finally {
			busyId = null;
		}
	}

	function formatTime(iso: string): string {
		const ts = Date.parse(iso);
		if (!Number.isFinite(ts)) return '';
		return new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' }).format(new Date(ts));
	}
</script>

<div class="pc-root" data-comment-mode={commentMode ? 'true' : undefined}>
	{#if commentMode}
		<button
			type="button"
			class="pc-backdrop"
			aria-label="Click anywhere on the preview to pin a comment"
			onclick={handleSurfaceClick}
		></button>
	{/if}

	<div class="pc-status-strip">
		{#if loading}
			<div class="pc-pill" role="status" aria-live="polite">Loading comments…</div>
		{:else if error}
			<div class="pc-pill pc-pill-error" role="alert">
				<span>{error}</span>
				<Button variant="secondary" size="sm" onclick={onRetry}>Retry</Button>
			</div>
		{:else if commentMode && visibleThreads.length === 0 && !pendingPin}
			<div class="pc-pill" role="status">Click anywhere to drop a comment pin</div>
		{/if}
		{#if resolvedCount > 0}
			<button type="button" class="pc-toggle" aria-pressed={showResolved} onclick={() => (showResolved = !showResolved)}>
				{showResolved ? 'Hide resolved' : `Show resolved (${resolvedCount})`}
			</button>
		{/if}
	</div>

	{#each visibleThreads as thread (thread.root.id)}
		{@const selected = thread.root.id === selectedCommentId}
		<button
			type="button"
			class="pc-pin"
			data-status={thread.root.status}
			data-selected={selected ? 'true' : undefined}
			style={`left: ${thread.root.x_pct ?? 50}%; top: ${thread.root.y_pct ?? 50}%;`}
			aria-label={`Comment #${thread.number}${thread.root.status === 'resolved' ? ' (resolved)' : ''}`}
			onclick={() => {
				onCancelPin();
				onSelectComment(selected ? null : thread.root.id);
			}}
		>
			{thread.number}
		</button>
	{/each}

	{#if pendingPin}
		<span class="pc-pin pc-pin-draft" style={`left: ${pendingPin.xPct}%; top: ${pendingPin.yPct}%;`} aria-hidden="true">+</span>
		<div class="pc-card-host">
			<form class="pc-card" onsubmit={submitNewPin}>
				<div class="pc-card-head">
					<div class="pc-card-meta">
						<Badge tone="accent">New pin</Badge>
						{#if pendingPin.selector}
							<span class="pc-selector">{pendingPin.selector}</span>
						{/if}
					</div>
					<Button variant="ghost" size="sm" iconOnly ariaLabel="Cancel pin" onclick={() => { draftBody = ''; onCancelPin(); }}>
						<X size={15} aria-hidden="true" />
					</Button>
				</div>
				<textarea
					class="pc-textarea"
					rows={3}
					placeholder="Describe what should change here…"
					bind:value={draftBody}
					disabled={submitting}
					aria-label="Comment text"
				></textarea>
				<div class="pc-card-footer">
					<Button variant="secondary" size="sm" onclick={() => { draftBody = ''; onCancelPin(); }}>Cancel</Button>
					<Button type="submit" variant="primary" size="sm" loading={submitting} disabled={!draftBody.trim()}>
						<Send size={14} aria-hidden="true" />
						<span>Post comment</span>
					</Button>
				</div>
			</form>
		</div>
	{/if}

	{#if activeThread}
		<div class="pc-card-host">
			<section class="pc-card" aria-label={`Comment thread #${activeThread.number}`}>
				<div class="pc-card-head">
					<div class="pc-card-meta">
						<Badge tone={activeThread.root.status === 'resolved' ? 'neutral' : 'accent'}>#{activeThread.number} · {activeThread.root.status === 'resolved' ? 'Resolved' : 'Open'}</Badge>
						<span class="pc-time">{formatTime(activeThread.root.created_at)}</span>
					</div>
					<Button variant="ghost" size="sm" iconOnly ariaLabel="Close thread" onclick={() => onSelectComment(null)}>
						<X size={15} aria-hidden="true" />
					</Button>
				</div>

				<div class="pc-thread-body">
					<div class="pc-message">
						<span class="pc-author">{activeThread.root.author_name || 'Teammate'}</span>
						<p class="pc-text">{activeThread.root.body}</p>
						{#if activeThread.root.selector}
							<span class="pc-selector">{activeThread.root.selector}</span>
						{/if}
					</div>

					{#if activeThread.replies.length > 0}
						<div class="pc-replies">
							{#each activeThread.replies as reply (reply.id)}
								<div class="pc-reply">
									<div class="pc-reply-head">
										<span class="pc-author">{reply.author_name || 'Teammate'}</span>
										<span class="pc-time">{formatTime(reply.created_at)}</span>
									</div>
									<p class="pc-text">{reply.body}</p>
								</div>
							{/each}
						</div>
					{/if}

					<form class="pc-reply-form" onsubmit={submitReply}>
						<input
							class="pc-input"
							type="text"
							placeholder="Reply to thread…"
							bind:value={replyBody}
							disabled={submitting}
							aria-label="Reply text"
						/>
						<Button type="submit" variant="secondary" size="sm" loading={submitting} disabled={!replyBody.trim()} ariaLabel="Send reply">Reply</Button>
					</form>
				</div>

				<div class="pc-card-footer pc-card-footer-three">
					<Button variant="danger" size="sm" disabled={busyId === activeThread.root.id} onclick={() => removeThread(activeThread)}>
						<Trash2 size={14} aria-hidden="true" />
						<span>Delete</span>
					</Button>
					<Button variant="secondary" size="sm" disabled={busyId === activeThread.root.id} onclick={() => toggleResolved(activeThread)}>
						{#if activeThread.root.status === 'open'}
							<CheckCircle2 size={14} aria-hidden="true" />
							<span>Resolve</span>
						{:else}
							<RotateCcw size={14} aria-hidden="true" />
							<span>Reopen</span>
						{/if}
					</Button>
					<Button variant="primary" size="sm" onclick={() => onSendToKoda(activeThread)}>
						<Sparkles size={14} aria-hidden="true" />
						<span>Send to Koda</span>
					</Button>
				</div>
			</section>
		</div>
	{/if}
</div>

<style>
	.pc-root {
		container-type: inline-size;
		position: absolute;
		inset: 0;
		z-index: 15;
		pointer-events: none;
	}

	.pc-backdrop {
		position: absolute;
		inset: 0;
		border: 0;
		padding: 0;
		background: transparent;
		cursor: crosshair;
		pointer-events: auto;
	}

	.pc-status-strip {
		position: absolute;
		top: 10px;
		left: 12px;
		right: 12px;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 8px;
		pointer-events: none;
	}

	.pc-pill {
		pointer-events: auto;
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 6px 12px;
		border-radius: var(--nv-r-pill);
		background: color-mix(in oklab, var(--nv-elevated) 92%, transparent);
		backdrop-filter: blur(12px);
		border: 1px solid var(--nv-border-strong);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		box-shadow: var(--nv-shadow-card);
	}

	.pc-pill-error {
		border-color: color-mix(in oklab, var(--nv-danger) 40%, transparent);
		color: var(--nv-danger);
	}

	.pc-toggle {
		pointer-events: auto;
		min-height: 28px;
		padding-inline: 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: color-mix(in oklab, var(--nv-elevated) 92%, transparent);
		color: var(--nv-text-2);
		font: inherit;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
	}

	.pc-pin {
		pointer-events: auto;
		position: absolute;
		transform: translate(-50%, -50%);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border: 2px solid var(--nv-surface);
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-meta);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		box-shadow: var(--nv-shadow-float);
		cursor: pointer;
		touch-action: manipulation;
		transition: transform var(--nv-dur-fast) ease, opacity var(--nv-dur-fast) ease;
	}

	.pc-pin[data-status='resolved'] {
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		opacity: 0.78;
	}

	.pc-pin[data-selected='true'] {
		transform: translate(-50%, -50%) scale(1.16);
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.pc-pin-draft {
		pointer-events: none;
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
	}

	.pc-card-host {
		position: absolute;
		right: 14px;
		bottom: 64px;
		width: min(360px, calc(100% - 28px));
		pointer-events: none;
	}

	.pc-card {
		pointer-events: auto;
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 12px;
		border-radius: var(--nv-r-lg);
		background: var(--nv-elevated);
		border: 1px solid var(--nv-border-strong);
		box-shadow: var(--nv-shadow-float), var(--nv-specular);
	}

	.pc-card-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding-bottom: 8px;
		border-bottom: 1px solid var(--nv-border);
	}

	.pc-card-meta {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		flex-wrap: wrap;
	}

	.pc-thread-body {
		display: flex;
		flex-direction: column;
		gap: 10px;
		max-height: 260px;
		overflow-y: auto;
	}

	.pc-message,
	.pc-reply {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.pc-replies {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding-left: 10px;
		border-left: 2px solid var(--nv-border-strong);
	}

	.pc-reply-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.pc-author {
		font-size: var(--nv-text-meta);
		font-weight: 600;
		color: var(--nv-text);
	}

	.pc-time {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.pc-text {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.pc-selector {
		display: inline-block;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.pc-textarea,
	.pc-input {
		width: 100%;
		box-sizing: border-box;
		border: 1px solid var(--nv-input-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-body);
		padding: 8px 10px;
	}

	.pc-textarea {
		resize: vertical;
		min-height: 68px;
	}

	.pc-reply-form {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.pc-card-footer {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
	}

	@container (max-width: 440px) {
		.pc-pin {
			width: 34px;
			height: 34px;
		}

		.pc-toggle {
			min-height: 38px;
		}

		.pc-card-host {
			left: 8px;
			right: 8px;
			bottom: 12px;
			width: auto;
		}

		.pc-textarea,
		.pc-input {
			font-size: 16px;
		}

		.pc-reply-form :global(.nv-btn) {
			min-height: 44px;
			padding-inline: 14px;
		}

		.pc-card-footer {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.pc-card-footer :global(.nv-btn) {
			min-height: 44px;
			width: 100%;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.pc-card-footer-three {
			grid-auto-flow: row;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.pc-card-footer-three :global(.nv-btn:last-child) {
			grid-column: 1 / -1;
		}
	}
</style>
